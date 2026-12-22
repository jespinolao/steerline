//! La lista «Fuente» junto al tiempo de tope a tope del cuadro «Simular».
//!
//! Ofrece la norma, los 6 s de Austroads AP-G34-23 (la opción por defecto),
//! el tiempo del vehículo que se simula, si tiene uno publicado
//! (`steerline_engine::lock_to_lock`), y «Otro». Con el cuadro abierto,
//! elegir la norma o el vehículo escribe su tiempo en la casilla, y escribir
//! en la casilla elige «Otro». La opción aceptada queda para el cuadro
//! siguiente de la sesión.

use std::collections::HashMap;

use ocs_plugin_api::dialog::{
    DialogActionResponse, DialogControl, DialogDef, DialogEvent, DialogValue,
};
use steerline_engine::lock_to_lock::{for_vehicle, STANDARD};
use steerline_engine::Vehicle;

use crate::steering::LOCK_TO_LOCK;

/// La lista en el cuadro.
pub(crate) const BASIS: &str = "lock_to_lock_basis";

/// Holgura (s) con que el tiempo de la casilla es el de una opción.
const SAME_TIME: f64 = 1e-9;

/// Una opción de la lista: de dónde sale el tiempo de tope a tope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LockToLockSource {
    /// La norma.
    #[default]
    Standard,
    /// El tiempo publicado del vehículo.
    Vehicle,
    /// El que se escriba.
    Other,
}

/// La lista de la fuente del tiempo de tope a tope; sin vehículo
/// (`Default`), sin «Vehículo».
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct LockToLockChoice {
    /// El tiempo publicado (s) del vehículo que se simula, si lo tiene.
    vehicle: Option<f64>,
}

impl LockToLockChoice {
    /// La lista del cuadro de una trayectoria de `vehicle`: con «Vehículo»
    /// solo si tiene un tiempo publicado.
    pub(crate) fn of(vehicle: &Vehicle) -> LockToLockChoice {
        LockToLockChoice {
            vehicle: for_vehicle(vehicle).map(|t| t.seconds),
        }
    }

    /// Las opciones, en el orden de la lista.
    fn options(self) -> Vec<LockToLockSource> {
        let mut options = vec![LockToLockSource::Standard];
        if self.vehicle.is_some() {
            options.push(LockToLockSource::Vehicle);
        }
        options.push(LockToLockSource::Other);
        options
    }

    /// El tiempo que escribe en la casilla la opción `source`; «Otro», ni el
    /// vehículo sin tiempo publicado, no escriben nada.
    fn seconds(self, source: LockToLockSource) -> Option<f64> {
        match source {
            LockToLockSource::Standard => Some(STANDARD.seconds),
            LockToLockSource::Vehicle => self.vehicle,
            LockToLockSource::Other => None,
        }
    }

    /// El rótulo de la opción `source` en la lista, con su tiempo.
    fn label(self, source: LockToLockSource) -> String {
        let seconds = |s: f64| crate::i18n::shortest(s);
        match (source, self.seconds(source)) {
            (LockToLockSource::Standard, Some(s)) => {
                tr!("simulate", "lock-to-lock-standard", seconds = seconds(s))
            }
            (LockToLockSource::Vehicle, Some(s)) => {
                tr!("simulate", "lock-to-lock-vehicle", seconds = seconds(s))
            }
            _ => tr!("simulate", "lock-to-lock-other"),
        }
    }

    /// El tiempo y la opción con que abre el cuadro, de los recordados en la
    /// sesión, `seconds` y `source`: la norma con sus 6 s, el vehículo con su
    /// tiempo y «Otro» con `seconds`. Si el vehículo no tiene tiempo
    /// publicado, la norma.
    pub(crate) fn opening(self, source: LockToLockSource, seconds: f64) -> (f64, LockToLockSource) {
        match source {
            LockToLockSource::Other => (seconds, source),
            _ => match self.seconds(source) {
                Some(time) => (time, source),
                None => (STANDARD.seconds, LockToLockSource::Standard),
            },
        }
    }

    /// `def` con la lista a la derecha de la casilla del tiempo, en su
    /// fila, en la opción `source`.
    pub(crate) fn beside_the_seconds(
        self,
        mut def: DialogDef,
        source: LockToLockSource,
    ) -> DialogDef {
        let options = self.options();
        let list = DialogControl::Choice {
            id: BASIS.into(),
            label: tr!("simulate", "lock-to-lock-basis"),
            options: options.iter().map(|&o| self.label(o)).collect(),
            default_index: options.iter().position(|&o| o == source).unwrap_or(0),
        };
        if let Some(row) = def
            .rows
            .iter_mut()
            .find(|r| r.controls.iter().any(|c| c.id() == Some(LOCK_TO_LOCK)))
        {
            row.controls.push(list);
        }
        def
    }

    /// Lo que cambia en el cuadro abierto tras `event`: al elegir la norma o
    /// el vehículo, su tiempo en la casilla, del mismo tipo que lo que ella
    /// trae (un número o, en una casilla de texto, el número escrito en el
    /// idioma); al escribir en la casilla, «Otro» en la lista. `None` si no
    /// cambia nada.
    pub(crate) fn on_action(self, event: &DialogEvent) -> Option<DialogActionResponse> {
        let options = self.options();
        let (id, value) = match event.control_id.as_str() {
            BASIS => {
                let Some(DialogValue::Choice { index, .. }) = &event.value else {
                    return None;
                };
                let seconds = self.seconds(*options.get(*index)?)?;
                let value = match event.current_values.get(LOCK_TO_LOCK) {
                    Some(DialogValue::Text(_)) => {
                        DialogValue::Text(crate::steering::typed_number(seconds))
                    }
                    _ => DialogValue::Number(seconds),
                };
                (LOCK_TO_LOCK, value)
            }
            LOCK_TO_LOCK => {
                let other = DialogValue::Choice {
                    index: options.len() - 1,
                    text: self.label(LockToLockSource::Other),
                };
                (BASIS, other)
            }
            _ => return None,
        };
        Some(DialogActionResponse::UpdateValues(HashMap::from([(
            id.to_string(),
            value,
        )])))
    }

    /// La opción que se acepta con `values`, con `seconds` en la casilla: la
    /// de la lista, si es «Otro» o si su tiempo es `seconds`; si la casilla
    /// tiene otro tiempo, «Otro». Sin la lista, la opción de `seconds`: la
    /// norma antes que el vehículo.
    pub(crate) fn read(
        self,
        values: &HashMap<String, DialogValue>,
        seconds: f64,
    ) -> LockToLockSource {
        let options = self.options();
        let listed = match values.get(BASIS) {
            Some(DialogValue::Choice { index, .. }) => options.get(*index).copied(),
            _ => None,
        };
        let shows = |source: LockToLockSource| {
            self.seconds(source)
                .is_some_and(|time| (time - seconds).abs() <= SAME_TIME)
        };
        match listed {
            Some(source) if source == LockToLockSource::Other || shows(source) => source,
            Some(_) => LockToLockSource::Other,
            None => options
                .into_iter()
                .find(|&source| shows(source))
                .unwrap_or(LockToLockSource::Other),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{speaking, Language};
    use steerline_engine::free::FreeSteer;
    use LockToLockSource::{Other, Standard, Vehicle};

    /// Con la Cat 745 (4,8 s) y con un vehículo sin tiempo publicado.
    const CAT: LockToLockChoice = LockToLockChoice { vehicle: Some(4.8) };
    const UNPUBLISHED: LockToLockChoice = LockToLockChoice { vehicle: None };

    fn library(id: &str) -> steerline_engine::Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == id)
            .unwrap()
    }

    /// El cuadro «Simular» con `seconds` en su casilla y la lista en
    /// `source`.
    fn dialog(choice: LockToLockChoice, seconds: f64, source: LockToLockSource) -> DialogDef {
        let shown = FreeSteer {
            lock_to_lock_s: seconds,
            ..FreeSteer::default()
        };
        choice.beside_the_seconds(crate::steering::speed_dialog(&shown, None), source)
    }

    /// El rótulo, las opciones y la elegida de la lista.
    fn basis(def: &DialogDef) -> (String, Vec<String>, usize) {
        def.rows
            .iter()
            .flat_map(|r| &r.controls)
            .find_map(|c| match c {
                DialogControl::Choice {
                    id,
                    label,
                    options,
                    default_index,
                } if id == BASIS => Some((label.clone(), options.clone(), *default_index)),
                _ => None,
            })
            .expect("la lista de la fuente del tiempo")
    }

    /// Un cambio en la casilla `control`, con `seconds` como lo da la casilla
    /// del tiempo en ese momento.
    fn event_with(control: &str, value: DialogValue, seconds: DialogValue) -> DialogEvent {
        DialogEvent {
            control_id: control.into(),
            action: "change".into(),
            value: Some(value),
            current_values: HashMap::from([(LOCK_TO_LOCK.to_string(), seconds)]),
        }
    }

    /// Un cambio en la casilla `control`, con la casilla numérica del tiempo
    /// en 6 s.
    fn event(control: &str, value: DialogValue) -> DialogEvent {
        event_with(control, value, DialogValue::Number(6.0))
    }

    fn update(id: &str, value: DialogValue) -> Option<DialogActionResponse> {
        Some(DialogActionResponse::UpdateValues(HashMap::from([(
            id.to_string(),
            value,
        )])))
    }

    /// «Vehículo» va solo con un tiempo publicado: del fabricante, de su
    /// clase o, en los de diseño, la norma o el de su propia norma.
    #[test]
    fn the_vehicle_option_needs_a_published_time() {
        for (id, options) in [
            (
                "ficha-dumper-cat-745",
                &["Norma: 6 s", "Vehículo: 4,8 s", "Otro"][..],
            ),
            (
                "ficha-automovil-toyota-yaris-2022",
                &["Norma: 6 s", "Vehículo: 4 s", "Otro"],
            ),
            ("aashto-wb-19", &["Norma: 6 s", "Vehículo: 6 s", "Otro"]),
            // Los camiones y buses de la VGU sueca, con el tiempo de ella.
            (
                "se-vgu-camion-pesado",
                &["Norma: 6 s", "Vehículo: 7,4 s", "Otro"],
            ),
            (
                "se-vgu-semirremolque",
                &["Norma: 6 s", "Vehículo: 7 s", "Otro"],
            ),
            ("ficha-minero-cat-777-05", &["Norma: 6 s", "Otro"]),
            ("ficha-minicargador-bobcat-s650", &["Norma: 6 s", "Otro"]),
        ] {
            let choice = LockToLockChoice::of(&library(id));
            assert_eq!(basis(&dialog(choice, 6.0, Standard)).1, options, "{id}");
        }
    }

    #[test]
    fn the_labels_in_both_languages() {
        let (label, options, _) = basis(&dialog(CAT, 6.0, Standard));
        assert_eq!(label, "Fuente:");
        assert_eq!(options, ["Norma: 6 s", "Vehículo: 4,8 s", "Otro"]);
        let (label, options, _) =
            speaking(Language::English, || basis(&dialog(CAT, 6.0, Standard)));
        assert_eq!(label, "Source:");
        assert_eq!(options, ["Standard: 6 s", "Vehicle: 4.8 s", "Other"]);
    }

    /// La lista va en la fila de la casilla del tiempo, a su derecha.
    #[test]
    fn the_list_goes_beside_the_seconds() {
        let def = dialog(CAT, 6.0, Standard);
        let row = def
            .rows
            .iter()
            .find(|r| r.controls.iter().any(|c| c.id() == Some(LOCK_TO_LOCK)))
            .expect("la casilla del tiempo");
        let ids: Vec<Option<&str>> = row.controls.iter().map(DialogControl::id).collect();
        assert_eq!(ids, [Some(LOCK_TO_LOCK), Some(BASIS)]);
    }

    /// El cuadro abre en la opción recordada: la norma con sus 6 s, el
    /// vehículo con su tiempo y «Otro» con el tiempo recordado. Si el
    /// vehículo no tiene tiempo publicado, abre en la norma.
    #[test]
    fn the_dialog_opens_on_the_remembered_source() {
        for (choice, remembered, seconds, opened) in [
            (CAT, Standard, 6.0, (6.0, Standard)),
            (CAT, Standard, 4.8, (6.0, Standard)),
            (CAT, Vehicle, 6.0, (4.8, Vehicle)),
            (CAT, Other, 5.5, (5.5, Other)),
            (UNPUBLISHED, Vehicle, 4.8, (6.0, Standard)),
            (UNPUBLISHED, Other, 5.5, (5.5, Other)),
        ] {
            assert_eq!(
                choice.opening(remembered, seconds),
                opened,
                "{choice:?}, {remembered:?} con {seconds} s"
            );
        }
        for (choice, source, index) in [
            (CAT, Standard, 0),
            (CAT, Vehicle, 1),
            (CAT, Other, 2),
            (UNPUBLISHED, Standard, 0),
            (UNPUBLISHED, Other, 1),
        ] {
            assert_eq!(basis(&dialog(choice, 6.0, source)).2, index, "{source:?}");
        }
    }

    #[test]
    fn picking_an_option_fills_the_seconds() {
        let picked = |choice: LockToLockChoice, index| {
            choice.on_action(&event(
                BASIS,
                DialogValue::Choice {
                    index,
                    text: String::new(),
                },
            ))
        };
        assert_eq!(
            picked(CAT, 0),
            update(LOCK_TO_LOCK, DialogValue::Number(6.0))
        );
        assert_eq!(
            picked(CAT, 1),
            update(LOCK_TO_LOCK, DialogValue::Number(4.8))
        );
        assert_eq!(picked(CAT, 2), None, "«Otro» deja lo escrito");
        assert_eq!(
            picked(UNPUBLISHED, 0),
            update(LOCK_TO_LOCK, DialogValue::Number(6.0))
        );
        assert_eq!(
            picked(UNPUBLISHED, 1),
            None,
            "sin tiempo publicado, la segunda es «Otro»"
        );
    }

    /// Una casilla de texto recibe el tiempo escrito con el separador
    /// decimal del idioma, como lo escribe el cuadro.
    #[test]
    fn a_text_box_gets_the_seconds_written_in_the_language() {
        let picked = || {
            let vehicle = DialogValue::Choice {
                index: 1,
                text: String::new(),
            };
            CAT.on_action(&event_with(BASIS, vehicle, DialogValue::Text("6".into())))
        };
        assert_eq!(
            picked(),
            update(LOCK_TO_LOCK, DialogValue::Text("4,8".into()))
        );
        assert_eq!(
            speaking(Language::English, picked),
            update(LOCK_TO_LOCK, DialogValue::Text("4.8".into()))
        );
    }

    #[test]
    fn typing_the_seconds_picks_other() {
        let typed = |choice: LockToLockChoice| {
            choice.on_action(&event(LOCK_TO_LOCK, DialogValue::Text("5".into())))
        };
        let other = |index| {
            update(
                BASIS,
                DialogValue::Choice {
                    index,
                    text: "Otro".into(),
                },
            )
        };
        assert_eq!(typed(CAT), other(2));
        assert_eq!(typed(UNPUBLISHED), other(1));
        // Otra casilla no la cambia.
        let speed = event("speed_kmh", DialogValue::Text("10".into()));
        assert_eq!(CAT.on_action(&speed), None);
    }

    /// Se acepta la opción de la lista si su tiempo es el de la casilla (u
    /// «Otro»); si la casilla tiene otro tiempo, «Otro». Sin la lista, la
    /// opción del tiempo de la casilla, la norma antes que el vehículo.
    #[test]
    fn the_accepted_source_matches_the_seconds() {
        let sent = |index: Option<usize>| -> HashMap<String, DialogValue> {
            index
                .map(|index| {
                    let listed = DialogValue::Choice {
                        index,
                        text: String::new(),
                    };
                    (BASIS.to_string(), listed)
                })
                .into_iter()
                .collect()
        };
        for (choice, listed, seconds, accepted) in [
            (CAT, Some(0), 6.0, Standard),
            (CAT, Some(1), 4.8, Vehicle),
            (CAT, Some(2), 6.0, Other),
            (CAT, Some(1), 5.0, Other),
            (CAT, Some(0), 4.8, Other),
            (CAT, None, 6.0, Standard),
            (CAT, None, 4.8, Vehicle),
            (CAT, None, 5.0, Other),
            (UNPUBLISHED, Some(1), 4.8, Other),
            (LockToLockChoice { vehicle: Some(6.0) }, None, 6.0, Standard),
        ] {
            assert_eq!(
                choice.read(&sent(listed), seconds),
                accepted,
                "{choice:?}, {listed:?} con {seconds} s"
            );
        }
    }

    /// Un vehículo hecho en «Crear vehículo», en castellano o en inglés, toma
    /// el tiempo del vehículo de la biblioteca del que es copia; la copia de
    /// una máquina sin tiempo publicado no tiene ninguno.
    #[test]
    fn a_custom_vehicle_takes_the_time_of_its_base() {
        use steerline_engine::lock_to_lock::{for_vehicle, Basis};
        let library = steerline_engine::library::builtin();
        let taken = crate::custom::taken_ids(&library);
        let typed = HashMap::from([
            ("id".to_string(), DialogValue::Text("volquete".into())),
            ("name".to_string(), DialogValue::Text("Volquete".into())),
        ]);
        for (base, time) in [
            ("ficha-dumper-cat-745", Some((4.8, Basis::Maker))),
            ("redevu-auto-468", Some((6.0, Basis::Standard))),
            ("ficha-cargador-cat-950gc", None),
        ] {
            let base = library.iter().find(|v| v.id == base).unwrap();
            for language in Language::ALL {
                let copy = speaking(language, || {
                    let draft = crate::custom::read_response(base, &typed, &taken).unwrap();
                    crate::custom::build(base, &draft, &taken).unwrap().0
                });
                assert_eq!(copy.id, "volquete");
                let found = for_vehicle(&copy).map(|t| (t.seconds, t.basis));
                assert_eq!(found, time, "{} {language:?}", base.id);
            }
        }
    }
}
