//! Selección de dirección auxiliar para una maniobra. El id de catálogo permanece intacto.
use ocs_plugin_api::dialog::{DialogControl, DialogRow, DialogValue};
use std::collections::HashMap;
use steerline_engine::{vehicle::RearSteering, Unit, Vehicle};

/// Id que sigue usando el catálogo. Los sufijos solo configuran la selección.
pub fn id(selection: &str) -> &str {
    selection.split('@').next().unwrap_or(selection)
}

enum Setting {
    CounterPhase,
    Manual { unit: usize, degrees: f64 },
}

fn setting(token: &str) -> Option<Setting> {
    let token = token.to_ascii_uppercase();
    if token == "CONTRAFASE" {
        return Some(Setting::CounterPhase);
    }
    let (unit, degrees) = token.strip_prefix("BOGIE")?.split_once('=')?;
    let unit = unit.parse::<usize>().ok()?.checked_sub(1)?;
    let degrees = degrees.replace(',', ".").parse::<f64>().ok()?;
    // Ningún bogie admite 90° o más (`RearSteering::validate`).
    (unit > 0 && degrees.is_finite() && degrees.abs() < 90.0)
        .then_some(Setting::Manual { unit, degrees })
}

pub fn valid_selection(selection: &str) -> bool {
    steerline_engine::library::is_valid_id(id(selection))
        && selection
            .split('@')
            .skip(1)
            .all(|token| setting(token).is_some())
}

/// Conserva el tope exacto al reabrir una consigna guardada en grados, que
/// `selection` redondea a la diezmilésima.
fn set_bogie_degrees(unit: &mut Unit, degrees: f64) -> Result<(), String> {
    let angle = match unit.rear_steering {
        Some(RearSteering::Manual { max_angle, .. })
            if (degrees.abs() - max_angle.to_degrees()).abs() < 1e-3 =>
        {
            max_angle.copysign(degrees)
        }
        _ => degrees.to_radians(),
    };
    unit.set_manual_rear_steer(angle)
        .map_err(|e| crate::engine_text::rear_steering_error(&e))
}

/// Configura una copia del vehículo y comprueba cada mando contra el equipo de esa unidad.
pub fn configured(vehicles: &[Vehicle], selection: &str) -> Result<Vehicle, String> {
    let mut vehicle = super::find(vehicles, id(selection))?.clone();
    for unit in &mut vehicle.units {
        match &mut unit.rear_steering {
            Some(RearSteering::CounterPhase { enabled, .. }) => *enabled = false,
            Some(RearSteering::Manual { angle, .. }) => *angle = 0.0,
            Some(
                RearSteering::RearOnly
                | RearSteering::SkidSteer
                | RearSteering::ArticulatedSymmetric { .. }
                | RearSteering::ArticulatedFrontSteer { .. }
                | RearSteering::ByArticulation { .. }
                | RearSteering::Reach { .. },
            )
            | None => {}
        }
    }
    for token in selection.split('@').skip(1) {
        let setting =
            setting(token).ok_or_else(|| tr!("rear-steering", "bad-setting", token = token))?;
        match setting {
            Setting::CounterPhase => vehicle.units[0]
                .set_counterphase(true)
                .map_err(|e| crate::engine_text::rear_steering_error(&e))?,
            Setting::Manual { unit, degrees } => {
                let bogie = vehicle
                    .units
                    .get_mut(unit)
                    .ok_or_else(|| tr!("rear-steering", "no-such-unit", unit = (unit + 1)))?;
                if !matches!(bogie.rear_steering, Some(RearSteering::Manual { .. })) {
                    return Err(tr!("rear-steering", "no-bogie", unit = (unit + 1)));
                }
                set_bogie_degrees(bogie, degrees).map_err(|e| {
                    tr!("rear-steering", "bogie-error", unit = (unit + 1), error = e)
                })?;
            }
        }
    }
    Ok(vehicle)
}

/// Token único para el comando LIBRARY y el archivo de selección entre sesiones.
pub fn selection(vehicle: &Vehicle) -> String {
    let mut token = vehicle.id.clone();
    for (i, unit) in vehicle.units.iter().enumerate() {
        match unit.rear_steering {
            Some(RearSteering::CounterPhase { enabled: true, .. }) => token.push_str("@CONTRAFASE"),
            Some(RearSteering::Manual { angle, .. }) if angle != 0.0 => {
                use std::fmt::Write;
                write!(token, "@BOGIE{}={}", i + 1, grados(angle.to_degrees())).unwrap();
            }
            _ => {}
        }
    }
    token
}

/// Grados con coma decimal, hasta la diezmilésima y sin ceros finales.
fn grados(value: f64) -> String {
    let text = format!("{value:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.replace('.', ",")
}

pub fn controls(vehicle: &Vehicle) -> Vec<DialogRow> {
    vehicle
        .units
        .iter()
        .enumerate()
        .filter_map(|(i, unit)| {
            let control = match unit.rear_steering? {
                RearSteering::RearOnly
                | RearSteering::SkidSteer
                | RearSteering::ArticulatedSymmetric { .. }
                | RearSteering::ArticulatedFrontSteer { .. }
                | RearSteering::ByArticulation { .. }
                | RearSteering::Reach { .. } => return None,
                RearSteering::CounterPhase { enabled, .. } => DialogControl::Choice {
                    id: "counterphase".into(),
                    label: tr!("rear-steering", "steering"),
                    options: vec![
                        tr!("rear-steering", "front-only"),
                        tr!("rear-steering", "counter-phase"),
                    ],
                    default_index: usize::from(enabled),
                },
                RearSteering::Manual { angle, .. } => crate::steering::number(
                    &format!("bogie_{}", i + 1),
                    &tr!("rear-steering", "bogie-angle", unit = (i + 1)),
                    angle.to_degrees(),
                ),
            };
            Some(DialogRow::new(vec![control]))
        })
        .collect()
}

pub fn update(vehicle: &mut Vehicle, values: &HashMap<String, DialogValue>) -> Result<(), String> {
    for (i, unit) in vehicle.units.iter_mut().enumerate() {
        match &unit.rear_steering {
            Some(RearSteering::CounterPhase { .. }) => {
                if let Some(value) = values.get("counterphase") {
                    match value {
                        DialogValue::Choice { index, .. } if *index <= 1 => unit
                            .set_counterphase(*index == 1)
                            .map_err(|e| crate::engine_text::rear_steering_error(&e))?,
                        _ => return Err(tr!("rear-steering", "choose-mode")),
                    }
                }
            }
            Some(RearSteering::Manual { .. }) => {
                if let Some(value) = values.get(&format!("bogie_{}", i + 1)) {
                    let Some(degrees) = crate::steering::entered(Some(value)) else {
                        return Err(tr!("rear-steering", "bogie-degrees"));
                    };
                    set_bogie_degrees(unit, degrees).map_err(|e| {
                        tr!("rear-steering", "bogie-error", unit = (i + 1), error = e)
                    })?;
                }
            }
            Some(
                RearSteering::RearOnly
                | RearSteering::SkidSteer
                | RearSteering::ArticulatedSymmetric { .. }
                | RearSteering::ArticulatedFrontSteer { .. }
                | RearSteering::ByArticulation { .. }
                | RearSteering::Reach { .. },
            )
            | None => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use steerline_engine::library::builtin;

    /// The WB-19 with a steerable bogie on its trailer, limited to ±30°.
    fn rig() -> Vehicle {
        let mut rig = builtin()
            .into_iter()
            .find(|v| v.id == "aashto-wb-19")
            .unwrap();
        rig.units[1].rear_steering = Some(RearSteering::Manual {
            max_angle: 30_f64.to_radians(),
            angle: 0.0,
        });
        rig
    }

    #[test]
    fn the_bogie_angle_is_written_with_a_decimal_comma_and_reads_back() {
        let mut rig = rig();
        rig.units[1]
            .set_manual_rear_steer(-12.5_f64.to_radians())
            .unwrap();
        let token = selection(&rig);
        assert_eq!(token, "aashto-wb-19@BOGIE2=-12,5");
        let back = configured(std::slice::from_ref(&rig), &token).unwrap();
        assert!((back.units[1].manual_rear_steer() - -12.5_f64.to_radians()).abs() < 1e-12);
    }

    #[test]
    fn a_wrong_bogie_setting_is_refused_with_the_setting() {
        let vehicles = [rig()];
        for bad in [
            "aashto-wb-19@BOGIE2=1e308",
            "aashto-wb-19@BOGIE1=5",
            "aashto-wb-19@TRASERA",
        ] {
            let err = configured(&vehicles, bad).unwrap_err();
            assert!(err.contains(bad.split('@').nth(1).unwrap()), "{err}");
            assert!(err.len() < 300 && err.ends_with('.'), "{err}");
        }
        let err = configured(&vehicles, "aashto-wb-19@BOGIE2=45").unwrap_err();
        assert!(err.contains("unidad 2") && err.contains("30,00°"), "{err}");
        assert!(
            err.starts_with(char::is_uppercase) && err.ends_with('.'),
            "{err}"
        );
    }

    /// La motoniveladora gira con un solo mando: no tiene modos que elegir, y
    /// la contrafase que tenía antes ya no se le puede pedir.
    #[test]
    fn the_grader_has_no_steering_mode_to_choose() {
        let vehicles = builtin();
        let grader = configured(&vehicles, "ficha-motoniveladora-cat-140").unwrap();
        assert!(grader.frame_steer().is_some());
        assert!(controls(&grader).is_empty());
        assert_eq!(selection(&grader), "ficha-motoniveladora-cat-140");
        let err = configured(&vehicles, "ficha-motoniveladora-cat-140@CONTRAFASE").unwrap_err();
        assert_eq!(
            err,
            "Esta unidad carece de dirección trasera en contrafase."
        );
    }
}
