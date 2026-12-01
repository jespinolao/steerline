//! `STLN VOLANTE`: el radio de giro de los clics Libre y Arco.
//!
//! Un cuadro con una casilla fija el radio que usan los clics que se
//! conduzcan después (igual al mínimo: el mínimo del vehículo). Si hay una conducción
//! guardada, al cerrar el cuadro se retoma con `STLN RETOMAR` (un paso de
//! un comando interactivo no tiene el dibujo, así que se pide a la línea de
//! comandos).
//!
//! La velocidad, el tiempo de tope a tope, el peralte y la fricción lateral
//! ya no rigen Libre: los pide el cuadro «Simular» (`speed_dialog` y
//! `read_speed`, que usa `STLN SIMULAR`).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use ocs_plugin_api::dialog::{
    DialogActionResponse, DialogControl, DialogDef, DialogEvent, DialogResponse, DialogRow,
    DialogValue, VerticalAlign,
};
use ocs_plugin_api::host::{CommandStep, InteractiveCommand};
use steerline_engine::free::FreeSteer;
use steerline_engine::side_friction::{table_friction, Standard};

/// Comando con que el cuadro pide retomar la conducción guardada.
pub const RESUME: &str = "STLN RETOMAR";

/// Un radio a esta distancia (m) del mínimo o menos es el mínimo: medio
/// centímetro, para que la cifra que muestra el cuadro (2 decimales) valga.
const AT_MINIMUM: f64 = 0.005;

pub(crate) const RADIUS: &str = "radius";
pub(crate) const SPEED: &str = "speed_kmh";
pub(crate) const LOCK_TO_LOCK: &str = "lock_to_lock_s";
pub(crate) const SUPERELEVATION: &str = "superelevation_pct";
pub(crate) const FRICTION: &str = "friction";

/// La casilla junto a la fricción lateral con la de la tabla.
pub(crate) const TABLE_FRICTION: &str = "table_friction";

/// Rango del peralte, en %.
pub(crate) const SUPERELEVATION_RANGE: (f64, f64) = (-10.0, 10.0);
/// Rango de la fricción lateral fijada.
pub(crate) const FRICTION_RANGE: (f64, f64) = (0.05, 0.5);

pub(crate) fn text(id: &str, label: &str, default: String) -> DialogControl {
    DialogControl::Text {
        id: id.into(),
        label: label.into(),
        default,
    }
}

/// Una casilla para el número `value`, escrito como se escribe en el cuadro
/// (`typed_number`): con el separador decimal del idioma. Es una casilla de
/// texto: la numérica de OCS escribe y lee los decimales siempre con punto.
/// Lo escrito se lee con `entered`, con coma o con punto.
pub(crate) fn number(id: &str, label: &str, value: f64) -> DialogControl {
    text(id, label, typed_number(value))
}

/// El número que trae `value`: lo escrito en una casilla de texto (con coma
/// o con punto decimal, en cualquier idioma) o un número; `None` si no es un
/// número finito.
pub(crate) fn entered(value: Option<&DialogValue>) -> Option<f64> {
    match value {
        Some(DialogValue::Number(x)) if x.is_finite() => Some(*x),
        Some(DialogValue::Text(t)) => parsed(t),
        _ => None,
    }
}

/// Se muestra con 4 decimales (0,1 mm), como el cuadro de vehículo propio:
/// un número más largo se vería ilegible.
pub(crate) fn shown(x: f64) -> f64 {
    (x * 1e4).round() / 1e4
}

/// Un radio en metros con 3 decimales: un radio rechazado y el mínimo se
/// distinguen siempre (difieren en más de `AT_MINIMUM`).
fn to_the_millimetre(x: f64) -> String {
    crate::i18n::fixed(x, 3)
}

/// Lo que muestran las casillas de `speed_dialog`: velocidad (km/h), tiempo
/// (s) y, ya escritos, peralte (%) y fricción (vacía: la de la tabla).
#[derive(Debug, Clone, PartialEq)]
struct Fields {
    speed: f64,
    time: f64,
    superelevation: String,
    friction: String,
}

/// Un número como se escribe en el cuadro: con el separador decimal del
/// idioma, coma en castellano y punto en inglés. Se lee con cualquiera de
/// los dos (`parsed`).
pub(crate) fn typed_number(x: f64) -> String {
    crate::i18n::shortest(shown(x))
}

/// Las casillas con los ajustes `current`.
fn fields(current: &FreeSteer) -> Fields {
    Fields {
        speed: current.speed_kmh,
        time: current.lock_to_lock_s,
        superelevation: typed_number(current.superelevation * 100.0),
        friction: current.friction.map(typed_number).unwrap_or_default(),
    }
}

/// El radio que muestra la casilla al abrir el cuadro: el fijado, nunca menos
/// que el mínimo; sin radio fijado, el mínimo.
fn shown_radius(min_radius: f64, current: Option<f64>) -> f64 {
    shown(current.map_or(min_radius, |r| r.max(min_radius)))
}

/// El cuadro del radio de giro. `current` es el radio fijado (`None`: el
/// mínimo, que es lo que muestra la casilla; tras un rechazo, lo escrito);
/// `error`, si lo hay, la razón por la que el intento anterior no se guardó.
/// `min_radius` va en metros, aunque el dibujo esté en milímetros.
pub(crate) fn radius_dialog(
    min_radius: f64,
    current: Option<f64>,
    error: Option<&str>,
) -> DialogDef {
    let mut def = DialogDef::new(tr!("steering", "title"))
        .submit_label(tr!("common", "ok"))
        .cancel_label(tr!("common", "cancel"))
        .width(520.0);
    if let Some(error) = error {
        def = def.with_control(DialogControl::InfoText {
            text: tr!("steering", "not-saved", error = error),
            align_h: None,
        });
    }
    def.with_control(number(
        RADIUS,
        &tr!("steering", "radius"),
        current.unwrap_or(min_radius),
    ))
}

/// El cuadro «Simular»: velocidad, tiempo de tope a tope, peralte y
/// fricción lateral con los ajustes `current` y, si la hay, la razón por la
/// que el intento anterior no se simuló.
pub(crate) fn speed_dialog(current: &FreeSteer, error: Option<&str>) -> DialogDef {
    let Fields {
        speed,
        time,
        superelevation,
        friction,
    } = fields(current);
    let mut def = DialogDef::new(tr!("simulate", "title"))
        .submit_label(tr!("simulate", "submit"))
        .cancel_label(tr!("common", "cancel"))
        .width(520.0);
    if let Some(error) = error {
        def = def.with_control(DialogControl::InfoText {
            text: tr!("simulate", "not-simulated", error = error),
            align_h: None,
        });
    }
    def.with_control(number(SPEED, &tr!("simulate", "speed"), speed))
        .with_control(number(LOCK_TO_LOCK, &tr!("simulate", "lock-to-lock"), time))
        .with_control(text(
            SUPERELEVATION,
            &tr!("simulate", "superelevation"),
            superelevation,
        ))
        .with_row(friction_row(friction, speed, current.standard))
}

/// La fricción de la tabla de `standard` a `speed` (km/h), como «0,28 (MOP,
/// 30 km/h)», si la casilla de la fricción, `friction`, está vacía: es la
/// que se usa. Bajo la primera velocidad de la tabla rige su primera fila,
/// y el texto dice «desde» esa velocidad; sobre la última rige la última, y
/// el texto nombra su velocidad. Vacío con una fricción fijada o sin una
/// velocidad positiva.
fn table_friction_text(standard: Standard, speed: Option<f64>, friction: &str) -> String {
    let table = standard.table();
    let (first, last) = (table[0].0, table[table.len() - 1].0);
    match speed {
        Some(kmh) if kmh > 0.0 && friction.trim().is_empty() => {
            let row = kmh.clamp(first, last);
            let friction =
                crate::i18n::shortest((table_friction(standard, row).0 * 1e3).round() / 1e3);
            let standard = crate::standard::short_name(standard);
            let speed = crate::drive::speed_text(row);
            if kmh < first {
                tr!(
                    "simulate",
                    "table-friction-from",
                    friction = friction,
                    standard = standard,
                    speed = speed
                )
            } else {
                tr!(
                    "simulate",
                    "table-friction",
                    friction = friction,
                    standard = standard,
                    speed = speed
                )
            }
        }
        _ => String::new(),
    }
}

/// `def` con lo escrito en `typed` en cada casilla de texto, tal cual: tras
/// un rechazo, el cuadro vuelve a mostrar lo que se escribió, sea o no un
/// número. Sin `typed`, `def` como está.
pub(crate) fn keep_typed(
    mut def: DialogDef,
    typed: Option<&HashMap<String, DialogValue>>,
) -> DialogDef {
    fn walk(c: &mut DialogControl, typed: &HashMap<String, DialogValue>) {
        match c {
            DialogControl::Text { id, default, .. } => {
                if let Some(DialogValue::Text(t)) = typed.get(id.as_str()) {
                    *default = t.clone();
                }
            }
            DialogControl::Row { controls, .. }
            | DialogControl::Column { controls, .. }
            | DialogControl::Fields { controls, .. } => {
                controls.iter_mut().for_each(|c| walk(c, typed))
            }
            _ => {}
        }
    }
    if let Some(typed) = typed {
        for row in &mut def.rows {
            row.controls.iter_mut().for_each(|c| walk(c, typed));
        }
    }
    def
}

/// `def` con la fricción de la tabla de `standard` según lo que muestran la
/// casilla de la fricción y la de la velocidad, `speed_key`: tras un
/// rechazo, la de lo que se escribió.
pub(crate) fn with_table_friction(
    mut def: DialogDef,
    speed_key: &str,
    standard: Standard,
) -> DialogDef {
    let mut shown = HashMap::new();
    for c in def.rows.iter().flat_map(|r| &r.controls) {
        let inner = match c {
            DialogControl::Row { controls, .. } => controls.as_slice(),
            other => std::slice::from_ref(other),
        };
        for c in inner {
            if let DialogControl::Text { id, default, .. } = c {
                shown.insert(id.clone(), DialogValue::Text(default.clone()));
            }
        }
    }
    let text = table_friction_text(
        standard,
        entered(shown.get(speed_key)),
        &written(&shown, FRICTION),
    );
    for c in def.rows.iter_mut().flat_map(|r| r.controls.iter_mut()) {
        if let DialogControl::Label { id, text: t, .. } = c {
            if id == TABLE_FRICTION {
                t.clone_from(&text);
            }
        }
    }
    def
}

/// La fila de la fricción lateral, con `friction` escrita, y a su lado la
/// de la tabla de `standard` a `speed` (km/h) mientras está vacía.
pub(crate) fn friction_row(friction: String, speed: f64, standard: Standard) -> DialogRow {
    let table = table_friction_text(standard, Some(speed), &friction);
    // Alineada abajo, la nota queda en la línea de la casilla y no a media
    // altura entre la casilla y su título.
    DialogRow::new(vec![
        text(FRICTION, &tr!("simulate", "side-friction"), friction),
        DialogControl::Label {
            id: TABLE_FRICTION.into(),
            text: table,
            align_h: None,
        },
    ])
    .with_align_v(VerticalAlign::Bottom)
}

/// La fricción de la tabla de `standard` que muestra el cuadro tras
/// `event`, si cambió la velocidad (la casilla `speed_key`) o la fricción;
/// `None` si cambió otra casilla.
pub(crate) fn table_friction_update(
    event: &DialogEvent,
    speed_key: &str,
    standard: Standard,
) -> Option<DialogActionResponse> {
    if event.control_id != speed_key && event.control_id != FRICTION {
        return None;
    }
    let mut values = event.current_values.clone();
    if let Some(value) = &event.value {
        values.insert(event.control_id.clone(), value.clone());
    }
    let text = table_friction_text(
        standard,
        entered(values.get(speed_key)),
        &written(&values, FRICTION),
    );
    Some(DialogActionResponse::UpdateValues(HashMap::from([(
        TABLE_FRICTION.to_string(),
        DialogValue::Text(text),
    )])))
}

pub(crate) fn value(
    values: &HashMap<String, DialogValue>,
    key: &str,
    what: &str,
) -> Result<f64, String> {
    entered(values.get(key)).ok_or_else(|| tr!("steering", "not-a-number", what = what))
}

pub(crate) fn positive(
    values: &HashMap<String, DialogValue>,
    key: &str,
    what: &str,
) -> Result<f64, String> {
    let x = value(values, key, what)?;
    if x > 0.0 {
        Ok(x)
    } else {
        Err(tr!("steering", "not-positive", what = what))
    }
}

/// `x` como se lee en un aviso: sin ceros de más y con el separador decimal
/// del idioma.
pub(crate) fn readable(x: f64) -> String {
    crate::i18n::shortest(shown(x))
}

/// Lo escrito en una casilla de texto, sin espacios; vacío si falta. Acepta
/// también un número, que se escribe como en el cuadro.
pub(crate) fn written(values: &HashMap<String, DialogValue>, key: &str) -> String {
    match values.get(key) {
        Some(DialogValue::Text(t)) => t.trim().to_string(),
        Some(DialogValue::Number(x)) if x.is_finite() => crate::i18n::shortest(*x),
        _ => String::new(),
    }
}

/// El número que es `text` (con punto o coma decimal, en cualquier idioma);
/// `None` si no lo es.
pub(crate) fn parsed(text: &str) -> Option<f64> {
    crate::i18n::parse_number(text).filter(|x| x.is_finite())
}

/// `radius` (m) como se guarda: `None` si está a medio centímetro del mínimo
/// o menos de él (el mínimo del vehículo, que sigue al vehículo si cambia);
/// un error si es menor que el mínimo.
pub(crate) fn radius_or_minimum(radius: f64, min_radius: f64) -> Result<Option<f64>, String> {
    // Holgura de redondeo: 7,52 − 7,515 puede dar un pelo más de 0,005.
    if (radius - min_radius).abs() <= AT_MINIMUM + 1e-9 {
        Ok(None)
    } else if radius < min_radius {
        Err(tr!(
            "steering",
            "below-minimum",
            radius = to_the_millimetre(radius),
            minimum = to_the_millimetre(min_radius)
        ))
    } else {
        Ok(Some(radius))
    }
}

/// Lee el radio que el usuario envió. Un radio a medio centímetro del mínimo
/// o menos se guarda como `None` (el mínimo del vehículo, que sigue al
/// vehículo si cambia).
pub fn read_radius(
    values: &HashMap<String, DialogValue>,
    min_radius: f64,
) -> Result<Option<f64>, String> {
    radius_or_minimum(
        value(values, RADIUS, &tr!("steering", "the-radius"))?,
        min_radius,
    )
}

/// El peralte (%) escrito en la casilla de texto `key`: vacío es 0 %; un
/// valor que no es un número o fuera de `SUPERELEVATION_RANGE` es un error.
pub(crate) fn read_superelevation(
    values: &HashMap<String, DialogValue>,
    key: &str,
) -> Result<f64, String> {
    let (low, high) = SUPERELEVATION_RANGE;
    let pct = match written(values, key).as_str() {
        "" => 0.0,
        t => parsed(t).ok_or_else(|| tr!("steering", "superelevation-not-a-number"))?,
    };
    if !(low..=high).contains(&pct) {
        return Err(tr!(
            "steering",
            "superelevation-range",
            value = readable(pct),
            low = readable(low),
            high = readable(high)
        ));
    }
    Ok(pct)
}

/// La fricción lateral escrita en la casilla de texto `key`: vacía es `None`
/// (la de la tabla); un valor que no es un número o fuera de
/// `FRICTION_RANGE` es un error.
pub(crate) fn read_friction(
    values: &HashMap<String, DialogValue>,
    key: &str,
) -> Result<Option<f64>, String> {
    let (low, high) = FRICTION_RANGE;
    match written(values, key).as_str() {
        "" => Ok(None),
        t => {
            let f = parsed(t).ok_or_else(|| tr!("steering", "friction-not-a-number"))?;
            if !(low..=high).contains(&f) {
                return Err(tr!(
                    "steering",
                    "friction-range",
                    value = readable(f),
                    low = readable(low),
                    high = readable(high)
                ));
            }
            Ok(Some(f))
        }
    }
}

/// Lee la velocidad, el tiempo de tope a tope, el peralte y la fricción que
/// el usuario envió; el radio queda en `None`. El peralte, en %, se guarda
/// como fracción; una fricción vacía es `None` (la de la tabla de
/// `standard`, que queda en los ajustes).
pub fn read_speed(
    values: &HashMap<String, DialogValue>,
    standard: Standard,
) -> Result<FreeSteer, String> {
    let speed_kmh = positive(values, SPEED, &tr!("steering", "the-speed"))?;
    let lock_to_lock_s = positive(values, LOCK_TO_LOCK, &tr!("steering", "the-lock-to-lock"))?;

    let pct = read_superelevation(values, SUPERELEVATION)?;
    let superelevation = pct / 100.0;
    let friction = read_friction(values, FRICTION)?;
    let f = friction.unwrap_or_else(|| table_friction(standard, speed_kmh).0);
    if superelevation + f <= 0.0 {
        return Err(tr!(
            "steering",
            "no-curve",
            superelevation = readable(pct),
            friction = readable(f)
        ));
    }
    Ok(FreeSteer {
        radius: None,
        speed_kmh,
        lock_to_lock_s,
        superelevation,
        friction,
        standard,
    })
}

/// Lo que se escribió en el cuadro «Simular», para volver a mostrarlo tras
/// un rechazo: cada casilla que se lee como número reemplaza la de `before`;
/// el peralte vacío es 0 % y la fricción vacía, la de la tabla.
pub(crate) fn typed_speed(values: &HashMap<String, DialogValue>, before: &FreeSteer) -> FreeSteer {
    let number = |key: &str, old: f64| entered(values.get(key)).unwrap_or(old);
    let superelevation = match written(values, SUPERELEVATION).as_str() {
        "" => 0.0,
        t => parsed(t).map_or(before.superelevation, |pct| pct / 100.0),
    };
    let friction = match written(values, FRICTION).as_str() {
        "" => None,
        t => parsed(t).or(before.friction),
    };
    FreeSteer {
        radius: before.radius,
        speed_kmh: number(SPEED, before.speed_kmh),
        lock_to_lock_s: number(LOCK_TO_LOCK, before.lock_to_lock_s),
        superelevation,
        friction,
        standard: before.standard,
    }
}

/// El radio enviado en `values`, si es un número; si no, `before`.
fn typed_radius(values: &HashMap<String, DialogValue>, before: f64) -> f64 {
    entered(values.get(RADIUS)).unwrap_or(before)
}

/// `STLN VOLANTE`.
pub struct SteeringDialog {
    min_radius: f64,
    /// El radio (m) que mostrar: el fijado o, tras un rechazo, lo que el
    /// usuario escribió.
    shown: f64,
    /// Los ajustes del complemento, donde se escribe al aceptar.
    slot: Arc<Mutex<FreeSteer>>,
    /// Hay una conducción guardada que retomar al cerrar el cuadro.
    resume: bool,
    error: Option<String>,
    /// Lo escrito en el cuadro rechazado, que vuelve a mostrarse tal cual.
    typed: Option<HashMap<String, DialogValue>>,
    closed: bool,
}

impl SteeringDialog {
    pub fn new(
        min_radius: f64,
        current: FreeSteer,
        slot: Arc<Mutex<FreeSteer>>,
        resume: bool,
    ) -> SteeringDialog {
        SteeringDialog {
            min_radius,
            shown: shown_radius(min_radius, current.radius),
            slot,
            resume,
            error: None,
            typed: None,
            closed: false,
        }
    }

    fn close(&mut self, accepted: bool) -> CommandStep {
        self.closed = true;
        match (self.resume, accepted) {
            (true, _) => CommandStep::Dispatch(RESUME.into()),
            (false, true) => CommandStep::Done,
            (false, false) => CommandStep::Cancel,
        }
    }
}

impl InteractiveCommand for SteeringDialog {
    fn prompt(&self) -> String {
        tr!("steering", "prompt")
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::Cancel
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        (!self.closed).then(|| {
            keep_typed(
                radius_dialog(self.min_radius, Some(self.shown), self.error.as_deref()),
                self.typed.as_ref(),
            )
        })
    }

    fn on_dialog_response(&mut self, response: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(values) = response else {
            return self.close(false);
        };
        match read_radius(&values, self.min_radius) {
            Ok(radius) => {
                // Solo el radio: la velocidad y lo demás de los ajustes siguen.
                self.slot.lock().unwrap_or_else(|e| e.into_inner()).radius = radius;
                self.shown = shown_radius(self.min_radius, radius);
                self.error = None;
                self.close(true)
            }
            Err(error) => {
                self.shown = typed_radius(&values, self.shown);
                self.error = Some(error);
                self.typed = Some(values);
                CommandStep::NeedPoint
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: f64 = 7.5128;

    /// La nota de la fricción de la tabla queda en la línea de su casilla:
    /// la fila se alinea abajo, no al medio del título y la casilla.
    #[test]
    fn the_friction_row_aligns_its_note_with_the_box() {
        let row = friction_row(String::new(), 60.0, Standard::Mop);
        assert_eq!(
            row.align_v,
            Some(ocs_plugin_api::dialog::VerticalAlign::Bottom)
        );
    }

    fn radius_only(radius: f64) -> HashMap<String, DialogValue> {
        HashMap::from([(RADIUS.to_string(), DialogValue::Number(radius))])
    }

    fn numbers(speed: f64, time: f64) -> HashMap<String, DialogValue> {
        HashMap::from([
            (SPEED.to_string(), DialogValue::Number(speed)),
            (LOCK_TO_LOCK.to_string(), DialogValue::Number(time)),
        ])
    }

    /// `numbers` con el peralte (%) y la fricción escritos tal cual.
    fn with_text(
        mut values: HashMap<String, DialogValue>,
        superelevation: &str,
        friction: &str,
    ) -> HashMap<String, DialogValue> {
        values.insert(
            SUPERELEVATION.into(),
            DialogValue::Text(superelevation.into()),
        );
        values.insert(FRICTION.into(), DialogValue::Text(friction.into()));
        values
    }

    /// Rótulo y texto por defecto de las casillas de texto.
    fn text_fields(def: &DialogDef) -> HashMap<String, (String, String)> {
        let mut out = HashMap::new();
        for row in &def.rows {
            for c in &row.controls {
                if let DialogControl::Text { id, label, default } = c {
                    out.insert(id.clone(), (label.clone(), default.clone()));
                }
            }
        }
        out
    }

    /// Rótulo de cada casilla.
    fn labels(def: &DialogDef) -> HashMap<String, String> {
        let mut out = HashMap::new();
        for row in &def.rows {
            for c in &row.controls {
                if let DialogControl::Number { id, label, .. }
                | DialogControl::Text { id, label, .. } = c
                {
                    out.insert(id.clone(), label.clone());
                }
            }
        }
        out
    }

    /// El número que trae escrito cada casilla al abrirse.
    fn defaults(def: &DialogDef) -> HashMap<String, f64> {
        fn collect(controls: &[DialogControl], out: &mut HashMap<String, f64>) {
            for c in controls {
                match c {
                    DialogControl::Number { id, default, .. } => {
                        out.insert(id.clone(), *default);
                    }
                    DialogControl::Text { id, default, .. } => {
                        if let Some(x) = parsed(default) {
                            out.insert(id.clone(), x);
                        }
                    }
                    DialogControl::Row { controls, .. }
                    | DialogControl::Column { controls, .. } => collect(controls, out),
                    _ => {}
                }
            }
        }
        let mut out = HashMap::new();
        for row in &def.rows {
            collect(&row.controls, &mut out);
        }
        out
    }

    fn texts(def: &DialogDef) -> Vec<String> {
        def.rows
            .iter()
            .flat_map(|r| r.controls.iter())
            .filter_map(|c| match c {
                DialogControl::InfoText { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_volante_dialog_has_a_single_radius_field_and_the_minimum() {
        let def = radius_dialog(MIN, Some(20.0), None);
        let shown = defaults(&def);
        assert_eq!(shown.len(), 1, "{shown:?}");
        assert_eq!(shown[RADIUS], 20.0);
        assert_eq!(labels(&def)[RADIUS], "Radio de giro (m):");
        assert_eq!(labels(&def).len(), 1, "una sola casilla");
        assert!(texts(&def).is_empty(), "{:?}", texts(&def));
        // Sin radio fijado, el campo muestra el mínimo.
        let def = radius_dialog(MIN, None, Some("falló"));
        assert_eq!(defaults(&def)[RADIUS], 7.5128);
        assert!(texts(&def)
            .iter()
            .any(|t| t.contains("No se guardó: falló")));
    }

    #[test]
    fn read_radius_refuses_a_radius_under_the_minimum() {
        let error = read_radius(&radius_only(7.0), MIN).unwrap_err();
        assert!(error.contains("menor que el mínimo"), "{error}");
        for bad in [f64::NAN, f64::INFINITY] {
            assert!(read_radius(&radius_only(bad), MIN).is_err(), "{bad}");
        }
        assert!(read_radius(&HashMap::new(), MIN).is_err());
    }

    #[test]
    fn a_radius_left_at_the_minimum_is_stored_as_the_minimum() {
        assert_eq!(read_radius(&radius_only(7.5128), MIN), Ok(None));
        // La cifra mostrada (4 decimales) también lo es.
        assert_eq!(read_radius(&radius_only(7.513), MIN), Ok(None));
        assert_eq!(read_radius(&radius_only(12.0), MIN), Ok(Some(12.0)));
    }

    #[test]
    fn the_minimum_as_displayed_is_the_minimum() {
        // 7,5128 se muestra 7,51 (redondea hacia abajo); 7,5172, 7,52 (hacia arriba).
        for min in [7.5128, 7.5172] {
            let def = radius_dialog(min, None, None);
            assert!(texts(&def).is_empty(), "{:?}", texts(&def));
            let typed = (min * 100.0).round() / 100.0;
            assert_eq!(
                read_radius(&radius_only(typed), min),
                Ok(None),
                "{min} / {typed}"
            );
        }
    }

    #[test]
    fn a_radius_a_centimetre_under_the_minimum_is_refused_with_two_different_numbers() {
        let error = read_radius(&radius_only(MIN - 0.01), MIN).unwrap_err();
        assert_eq!(
            error,
            "El radio de giro (7,503 m) es menor que el mínimo (7,513 m)."
        );
    }

    #[test]
    fn a_refused_dialog_reopens_with_what_was_typed_and_keeps_it_on_a_blank_field() {
        let slot = Arc::new(Mutex::new(FreeSteer::default()));
        let mut cmd = SteeringDialog::new(MIN, FreeSteer::default(), slot.clone(), false);
        let step = cmd.on_dialog_response(DialogResponse::Submitted(radius_only(3.0)));
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        assert_eq!(*slot.lock().unwrap(), FreeSteer::default());
        assert_eq!(defaults(&cmd.modal_dialog().unwrap())[RADIUS], 3.0);
        // Una casilla sin número conserva lo que mostraba.
        cmd.on_dialog_response(DialogResponse::Submitted(HashMap::new()));
        assert_eq!(defaults(&cmd.modal_dialog().unwrap())[RADIUS], 3.0);
    }

    /// Tras un rechazo, lo escrito que no es un número vuelve tal cual, no
    /// el número de antes.
    #[test]
    fn a_refused_volante_shows_what_was_typed() {
        let slot = Arc::new(Mutex::new(FreeSteer::default()));
        let mut cmd = SteeringDialog::new(MIN, FreeSteer::default(), slot, false);
        let typed = HashMap::from([(RADIUS.to_string(), DialogValue::Text("ancho".into()))]);
        let step = cmd.on_dialog_response(DialogResponse::Submitted(typed));
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        let again = cmd.modal_dialog().unwrap();
        assert_eq!(text_fields(&again)[RADIUS].1, "ancho");
        assert!(texts(&again)
            .iter()
            .any(|t| t.contains("debe ser un número")));
    }

    #[test]
    fn accepting_writes_only_the_radius_and_closes_by_the_mode() {
        let before = FreeSteer {
            radius: None,
            speed_kmh: 12.0,
            lock_to_lock_s: 4.5,
            superelevation: 0.04,
            friction: Some(0.12),
            standard: Standard::Mop,
        };
        let slot = Arc::new(Mutex::new(before));
        let mut plain = SteeringDialog::new(MIN, before, slot.clone(), false);
        let step = plain.on_dialog_response(DialogResponse::Submitted(radius_only(20.0)));
        assert!(matches!(step, CommandStep::Done), "{step:?}");
        assert_eq!(
            *slot.lock().unwrap(),
            FreeSteer {
                radius: Some(20.0),
                ..before
            }
        );
        assert!(plain.modal_dialog().is_none());

        let mut resuming = SteeringDialog::new(MIN, FreeSteer::default(), slot.clone(), true);
        let step = resuming.on_dialog_response(DialogResponse::Submitted(radius_only(25.0)));
        assert!(
            matches!(&step, CommandStep::Dispatch(line) if line == "STLN RETOMAR"),
            "{step:?}"
        );
        // El mínimo vuelve a ser «sin radio fijado».
        let mut back = SteeringDialog::new(MIN, FreeSteer::default(), slot.clone(), false);
        back.on_dialog_response(DialogResponse::Submitted(radius_only(MIN)));
        assert_eq!(slot.lock().unwrap().radius, None);
        assert_eq!(slot.lock().unwrap().speed_kmh, 12.0);
    }

    #[test]
    fn cancel_resumes_unchanged() {
        let slot = Arc::new(Mutex::new(FreeSteer::default()));
        let mut resuming = SteeringDialog::new(MIN, FreeSteer::default(), slot.clone(), true);
        let step = resuming.on_dialog_response(DialogResponse::Cancelled);
        assert!(
            matches!(&step, CommandStep::Dispatch(line) if line == "STLN RETOMAR"),
            "{step:?}"
        );
        let mut plain = SteeringDialog::new(MIN, FreeSteer::default(), slot.clone(), false);
        let step = plain.on_dialog_response(DialogResponse::Cancelled);
        assert!(matches!(step, CommandStep::Cancel), "{step:?}");
        assert_eq!(*slot.lock().unwrap(), FreeSteer::default());
    }

    #[test]
    fn a_refused_dialog_stays_open_with_the_reason_and_writes_nothing() {
        let slot = Arc::new(Mutex::new(FreeSteer::default()));
        let mut cmd = SteeringDialog::new(MIN, FreeSteer::default(), slot.clone(), true);
        let step = cmd.on_dialog_response(DialogResponse::Submitted(radius_only(3.0)));
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        assert_eq!(*slot.lock().unwrap(), FreeSteer::default());
        let again = cmd.modal_dialog().expect("se vuelve a abrir");
        assert!(texts(&again)
            .iter()
            .any(|t| t.contains("menor que el mínimo")));
    }

    /// El texto de la casilla `id` que no se escribe (un `Label`).
    fn label_text(def: &DialogDef, wanted: &str) -> Option<String> {
        def.rows
            .iter()
            .flat_map(|r| r.controls.iter())
            .find_map(|c| match c {
                DialogControl::Label { id, text, .. } if id == wanted => Some(text.clone()),
                _ => None,
            })
    }

    /// Con la fricción vacía, junto a su casilla va la de la tabla del MOP
    /// a la velocidad del cuadro; con una fricción fijada, nada.
    #[test]
    fn the_empty_friction_shows_the_table_value_at_the_speed() {
        use crate::i18n::{speaking, Language};
        let at = |speed_kmh: f64, friction: Option<f64>| {
            let def = speed_dialog(
                &FreeSteer {
                    speed_kmh,
                    friction,
                    ..FreeSteer::default()
                },
                None,
            );
            label_text(&def, TABLE_FRICTION).expect("la fricción de la tabla")
        };
        for (speed, spanish, english) in [
            (25.0, "0,31 (MOP, 25 km/h)", "0.31 (MOP, 25 km/h)"),
            (30.0, "0,28 (MOP, 30 km/h)", "0.28 (MOP, 30 km/h)"),
            (60.0, "0,17 (MOP, 60 km/h)", "0.17 (MOP, 60 km/h)"),
            (100.0, "0,105 (MOP, 100 km/h)", "0.105 (MOP, 100 km/h)"),
        ] {
            assert_eq!(
                table_friction(Standard::Mop, speed).0,
                parsed(spanish.split(' ').next().unwrap()).unwrap()
            );
            assert_eq!(at(speed, None), spanish);
            assert_eq!(speaking(Language::English, || at(speed, None)), english);
        }
        assert_eq!(at(30.0, Some(0.15)), "");
        // La casilla va en la fila de la fricción, a su lado.
        let def = speed_dialog(&FreeSteer::default(), None);
        assert!(def.rows.iter().any(|r| {
            r.controls.len() == 2
                && r.controls[0].id() == Some(FRICTION)
                && r.controls[1].id() == Some(TABLE_FRICTION)
        }));
    }

    /// Bajo 25 km/h o sobre 100 km/h la tabla del MOP no tiene la velocidad:
    /// rige su primera o su última fila. Bajo la tabla, el valor dice «desde»
    /// su primera velocidad; sobre ella, nombra la última.
    #[test]
    fn outside_the_table_the_friction_names_the_row_it_uses() {
        use crate::i18n::{speaking, Language};
        let at = |speed_kmh: f64| {
            let def = speed_dialog(
                &FreeSteer {
                    speed_kmh,
                    ..FreeSteer::default()
                },
                None,
            );
            label_text(&def, TABLE_FRICTION).unwrap()
        };
        for (speed, spanish, english) in [
            (5.0, "0,31 (MOP, desde 25 km/h)", "0.31 (MOP, from 25 km/h)"),
            (120.0, "0,105 (MOP, 100 km/h)", "0.105 (MOP, 100 km/h)"),
            (27.5, "0,295 (MOP, 27,5 km/h)", "0.295 (MOP, 27.5 km/h)"),
        ] {
            assert_eq!(at(speed), spanish);
            assert_eq!(speaking(Language::English, || at(speed)), english);
        }
        // La de siempre, 5 km/h, al abrir el cuadro.
        assert_eq!(
            at(FreeSteer::default().speed_kmh),
            "0,31 (MOP, desde 25 km/h)"
        );
    }

    /// La nota nombra la norma de su tabla, con el mismo nombre corto en los
    /// dos idiomas.
    #[test]
    fn the_note_names_the_standard_of_its_table() {
        use crate::i18n::{speaking, Language};
        let at = |standard: Standard, speed_kmh: f64| {
            let def = speed_dialog(
                &FreeSteer {
                    speed_kmh,
                    standard,
                    ..FreeSteer::default()
                },
                None,
            );
            label_text(&def, TABLE_FRICTION).unwrap()
        };
        for (standard, speed, spanish, english) in [
            (
                Standard::Aashto,
                60.0,
                "0,17 (AASHTO, 60 km/h)",
                "0.17 (AASHTO, 60 km/h)",
            ),
            (
                Standard::Aashto,
                5.0,
                "0,4 (AASHTO, desde 15 km/h)",
                "0.4 (AASHTO, from 15 km/h)",
            ),
            (
                Standard::Aashto,
                150.0,
                "0,08 (AASHTO, 130 km/h)",
                "0.08 (AASHTO, 130 km/h)",
            ),
            (
                Standard::Es31Ic,
                45.0,
                "0,173 (3.1-IC, 45 km/h)",
                "0.173 (3.1-IC, 45 km/h)",
            ),
            (
                Standard::Es31Ic,
                30.0,
                "0,18 (3.1-IC, desde 40 km/h)",
                "0.18 (3.1-IC, from 40 km/h)",
            ),
        ] {
            assert_eq!(at(standard, speed), spanish);
            assert_eq!(speaking(Language::English, || at(standard, speed)), english);
        }
    }

    /// El peralte más la fricción de la tabla de la norma deben sumar más que
    /// cero, y la norma queda en los ajustes leídos.
    #[test]
    fn reading_the_dialog_checks_and_keeps_the_standard() {
        let values = HashMap::from([
            (SPEED.to_string(), DialogValue::Text("140".into())),
            (LOCK_TO_LOCK.to_string(), DialogValue::Text("6".into())),
            (SUPERELEVATION.to_string(), DialogValue::Text("-7".into())),
            (FRICTION.to_string(), DialogValue::Text(String::new())),
        ]);
        // A 140 km/h, el MOP da 0,105 y AASHTO 0,08: con −7 %, suman más que
        // cero; la 3.1-IC da 0,069, y no.
        assert_eq!(
            read_speed(&values, Standard::Mop).unwrap().standard,
            Standard::Mop
        );
        assert_eq!(
            read_speed(&values, Standard::Aashto).unwrap().standard,
            Standard::Aashto
        );
        assert!(read_speed(&values, Standard::Es31Ic).is_err());
    }

    /// Mientras se escribe, la fricción de la tabla sigue a la velocidad y
    /// desaparece si se escribe una fricción.
    #[test]
    fn the_table_friction_follows_what_is_typed() {
        use ocs_plugin_api::dialog::{DialogActionResponse, DialogEvent};
        let typed = |control: &str, speed: &str, friction: &str| {
            let event = DialogEvent {
                control_id: control.into(),
                action: "change".into(),
                value: Some(DialogValue::Text(
                    if control == SPEED { speed } else { friction }.into(),
                )),
                current_values: HashMap::from([
                    (SPEED.to_string(), DialogValue::Text(speed.into())),
                    (FRICTION.to_string(), DialogValue::Text(friction.into())),
                ]),
            };
            match table_friction_update(&event, SPEED, Standard::Mop) {
                Some(DialogActionResponse::UpdateValues(values)) => match &values[TABLE_FRICTION] {
                    DialogValue::Text(t) => Some(t.clone()),
                    other => panic!("{other:?}"),
                },
                None => None,
                Some(other) => panic!("{other:?}"),
            }
        };
        assert_eq!(
            typed(SPEED, "60", "").as_deref(),
            Some("0,17 (MOP, 60 km/h)")
        );
        assert_eq!(
            typed(SPEED, "27,5", "").as_deref(),
            Some("0,295 (MOP, 27,5 km/h)")
        );
        assert_eq!(typed(SPEED, "", "").as_deref(), Some(""));
        assert_eq!(typed(SPEED, "rápido", "").as_deref(), Some(""));
        assert_eq!(typed(FRICTION, "60", "0,2").as_deref(), Some(""));
        assert_eq!(
            typed(FRICTION, "60", " ").as_deref(),
            Some("0,17 (MOP, 60 km/h)")
        );
        // Otra casilla no la cambia.
        assert_eq!(typed(LOCK_TO_LOCK, "60", ""), None);
    }

    #[test]
    fn the_speed_dialog_has_speed_time_superelevation_and_friction_but_no_radius() {
        let current = FreeSteer {
            radius: Some(20.0),
            speed_kmh: 8.0,
            lock_to_lock_s: 4.5,
            ..FreeSteer::default()
        };
        let def = speed_dialog(&current, Some("falló"));
        let mut fields: Vec<String> = labels(&def).into_keys().collect();
        fields.sort();
        assert_eq!(fields, [FRICTION, LOCK_TO_LOCK, SPEED, SUPERELEVATION]);
        let shown = defaults(&def);
        assert_eq!((shown[SPEED], shown[LOCK_TO_LOCK]), (8.0, 4.5));
        assert!(texts(&def)
            .iter()
            .any(|t| t.contains("No se simuló: falló")));
        assert_eq!(def.title, "Simular");
        let text = text_fields(&def);
        let (label, default) = &text[SUPERELEVATION];
        assert!(label.starts_with("Peralte (%)"), "{label}");
        assert_eq!(default, "0");
        let (label, default) = &text[FRICTION];
        assert_eq!(label, "Fricción lateral:");
        assert_eq!(default, "");
        // Con valores: el peralte va en % y la fricción como se fijó.
        let banked = FreeSteer {
            superelevation: 0.06,
            friction: Some(0.15),
            ..FreeSteer::default()
        };
        let text = text_fields(&speed_dialog(&banked, None));
        assert_eq!(text[SUPERELEVATION].1, "6");
        assert_eq!(text[FRICTION].1, "0,15");
    }

    #[test]
    fn the_text_boxes_open_with_the_decimal_separator_of_the_language() {
        use crate::i18n::{speaking, Language};
        let banked = FreeSteer {
            superelevation: -0.045,
            friction: Some(0.15),
            ..FreeSteer::default()
        };
        let opened = |language| {
            speaking(language, || {
                let text = text_fields(&speed_dialog(&banked, None));
                (text[SUPERELEVATION].1.clone(), text[FRICTION].1.clone())
            })
        };
        assert_eq!(opened(Language::Spanish), ("-4,5".into(), "0,15".into()));
        assert_eq!(opened(Language::English), ("-4.5".into(), "0.15".into()));
        // Lo que no es texto vuelve a la casilla como se escribe en ella.
        let number = HashMap::from([(FRICTION.to_string(), DialogValue::Number(0.25))]);
        assert_eq!(written(&number, FRICTION), "0,25");
        let english = speaking(Language::English, || written(&number, FRICTION));
        assert_eq!(english, "0.25");
    }

    /// Las casillas de los números son de texto: se escriben con el
    /// separador del idioma y se leen con cualquiera de los dos.
    #[test]
    fn the_number_boxes_read_either_decimal_separator() {
        let values = with_text(
            HashMap::from([
                (SPEED.to_string(), DialogValue::Text("7,5".into())),
                (LOCK_TO_LOCK.to_string(), DialogValue::Text(" 4.5 ".into())),
            ]),
            "",
            "",
        );
        let free = read_speed(&values, Standard::Mop).unwrap();
        assert_eq!((free.speed_kmh, free.lock_to_lock_s), (7.5, 4.5));
        let mut bad = values.clone();
        bad.insert(SPEED.into(), DialogValue::Text("rápido".into()));
        let error = read_speed(&bad, Standard::Mop).unwrap_err();
        assert!(error.contains("velocidad debe ser un número"), "{error}");
        let radius = HashMap::from([(RADIUS.to_string(), DialogValue::Text("12,5".into()))]);
        assert_eq!(read_radius(&radius, MIN), Ok(Some(12.5)));
        let opened = |language| {
            crate::i18n::speaking(language, || {
                let def = speed_dialog(
                    &FreeSteer {
                        speed_kmh: 7.5,
                        ..FreeSteer::default()
                    },
                    None,
                );
                text_fields(&def)[SPEED].1.clone()
            })
        };
        assert_eq!(opened(crate::i18n::Language::Spanish), "7,5");
        assert_eq!(opened(crate::i18n::Language::English), "7.5");
    }

    #[test]
    fn read_speed_refuses_non_positive_or_non_finite_speed_and_time() {
        for bad in [0.0, -1.0, f64::NAN] {
            assert!(
                read_speed(&numbers(bad, 6.0), Standard::Mop).is_err(),
                "velocidad {bad}"
            );
            assert!(
                read_speed(&numbers(5.0, bad), Standard::Mop).is_err(),
                "tiempo {bad}"
            );
        }
        assert!(read_speed(&numbers(f64::INFINITY, 6.0), Standard::Mop).is_err());
        let mut missing = numbers(5.0, 6.0);
        missing.remove(SPEED);
        assert!(read_speed(&missing, Standard::Mop).is_err());
    }

    #[test]
    fn read_speed_leaves_the_radius_unset() {
        let free = read_speed(&numbers(10.0, 3.0), Standard::Mop).unwrap();
        assert_eq!(free.radius, None);
        assert_eq!((free.speed_kmh, free.lock_to_lock_s), (10.0, 3.0));
    }

    #[test]
    fn read_speed_takes_superelevation_in_percent_and_friction_or_none() {
        let free = read_speed(&with_text(numbers(30.0, 6.0), "6", "0.15"), Standard::Mop).unwrap();
        assert!((free.superelevation - 0.06).abs() < 1e-12);
        assert_eq!(free.friction, Some(0.15));
        // Vacíos: e = 0 y f según la tabla.
        for (e, f) in [("", ""), ("0", ""), ("  ", " ")] {
            let free = read_speed(&with_text(numbers(30.0, 6.0), e, f), Standard::Mop).unwrap();
            assert_eq!((free.superelevation, free.friction), (0.0, None), "{e:?}");
        }
        // La coma decimal también vale.
        let free =
            read_speed(&with_text(numbers(30.0, 6.0), "-2,5", "0,2"), Standard::Mop).unwrap();
        assert!((free.superelevation + 0.025).abs() < 1e-12);
        assert_eq!(free.friction, Some(0.2));
        // Sin las casillas en lo enviado, como vacías.
        let free = read_speed(&numbers(30.0, 6.0), Standard::Mop).unwrap();
        assert_eq!((free.superelevation, free.friction), (0.0, None));
        // Los bordes de los rangos valen.
        for (e, f) in [("-10", "0.5"), ("10", "0.05")] {
            assert!(read_speed(&with_text(numbers(30.0, 6.0), e, f), Standard::Mop).is_ok());
        }
    }

    #[test]
    fn read_speed_refuses_superelevation_and_friction_out_of_range_with_the_reason() {
        let bad = |e: &str, f: &str| {
            read_speed(&with_text(numbers(30.0, 6.0), e, f), Standard::Mop).unwrap_err()
        };
        for e in ["10.5", "-10.1", "50"] {
            let error = bad(e, "");
            assert!(
                error.contains("El peralte") && error.contains("entre -10 y 10 %"),
                "{error}"
            );
        }
        for f in ["0.04", "0.51", "1", "-0.1"] {
            let error = bad("0", f);
            assert!(
                error.contains("La fricción lateral") && error.contains("entre 0,05 y 0,5"),
                "{error}"
            );
        }
        // Los valores salen con sus decimales, no redondeados a dos.
        let error = bad("0", "0.049");
        assert!(error.contains("(0,049)"), "{error}");
        let error = bad("-8.25", "0.0825");
        assert!(
            error.contains("(-8,25 %)") && error.contains("(0,0825)"),
            "{error}"
        );
        for text in ["abc", "1e999", "NaN"] {
            assert!(bad(text, "").contains("peralte debe ser un número"));
            assert!(bad("0", text).contains("fricción lateral debe ser un número"));
        }
    }

    #[test]
    fn read_speed_refuses_superelevation_plus_friction_that_is_not_positive() {
        // e = −5 % con f = 0,05: suman 0.
        let error =
            read_speed(&with_text(numbers(30.0, 6.0), "-5", "0.05"), Standard::Mop).unwrap_err();
        assert!(error.contains("suman cero o menos"), "{error}");
        assert!(!error.contains("  "), "{error:?}");
        let error =
            read_speed(&with_text(numbers(30.0, 6.0), "-8", "0.05"), Standard::Mop).unwrap_err();
        assert!(error.contains("suman cero o menos"), "{error}");
        // Con f vacía se toma la de la tabla a la velocidad dada: a 30 km/h es
        // 0,28, así que −10 % aún suma 0,18; a 100 km/h, 0,105: suma 0,005.
        assert!(read_speed(&with_text(numbers(30.0, 6.0), "-10", ""), Standard::Mop).is_ok());
        assert!(read_speed(&with_text(numbers(100.0, 6.0), "-10", ""), Standard::Mop).is_ok());
        // Pero −10 % con f = 0,05 fijada no.
        let error = read_speed(
            &with_text(numbers(100.0, 6.0), "-10", "0.05"),
            Standard::Mop,
        )
        .unwrap_err();
        assert!(error.contains("suman cero o menos"), "{error}");
    }

    #[test]
    fn a_refused_speed_dialog_reopens_with_what_was_typed() {
        let before = FreeSteer::default();
        let typed = typed_speed(&with_text(numbers(30.0, -2.0), "12", "0,2"), &before);
        assert_eq!((typed.speed_kmh, typed.lock_to_lock_s), (30.0, -2.0));
        assert!((typed.superelevation - 0.12).abs() < 1e-12);
        assert_eq!(typed.friction, Some(0.2));
        // Lo que no es un número deja lo anterior; lo vacío, lo de siempre.
        let banked = FreeSteer {
            superelevation: 0.04,
            friction: Some(0.15),
            ..before
        };
        let kept = typed_speed(&with_text(HashMap::new(), "x", "y"), &banked);
        assert_eq!(kept, banked);
        let empty = typed_speed(&with_text(HashMap::new(), "", ""), &banked);
        assert_eq!((empty.superelevation, empty.friction), (0.0, None));
    }

    #[test]
    fn reopening_the_speed_dialog_with_its_own_values_keeps_them() {
        let current = FreeSteer {
            radius: None,
            speed_kmh: 40.0,
            lock_to_lock_s: 5.0,
            superelevation: 0.04,
            friction: Some(0.12),
            standard: Standard::Mop,
        };
        let def = speed_dialog(&current, None);
        // Como lo envía OCS: el texto de cada casilla.
        let values: HashMap<String, DialogValue> = text_fields(&def)
            .into_iter()
            .map(|(id, (_, text))| (id, DialogValue::Text(text)))
            .collect();
        assert_eq!(values.len(), 4);
        let back = read_speed(&values, Standard::Mop).unwrap();
        assert!((back.superelevation - 0.04).abs() < 1e-12);
        assert_eq!(back.friction, Some(0.12));
        assert_eq!((back.speed_kmh, back.lock_to_lock_s), (40.0, 5.0));
    }
}
