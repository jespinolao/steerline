//! Cambios a una trayectoria ya dibujada: volver a dibujarla, mover sus
//! puntos, cambiar su vehículo y borrarla.
//!
//! Un paso de un comando interactivo no tiene el dibujo a mano. Por eso los
//! comandos de este módulo solo eligen (la trayectoria, un punto, una
//! posición) sobre las trayectorias que `Catalog` leyó en `dispatch`, y
//! dejan lo que hay que escribir como un `Change` en el buzón; `apply` lo
//! escribe cuando llega `STLN FINISH <n>`.
use std::collections::HashMap;

use codec::xdata::{ExtendedDataRecord, XDataValue};
use codec::Handle;
use ocs_plugin_api::dialog::{DialogActionResponse, DialogDef, DialogEvent, DialogResponse};
use ocs_plugin_api::host::{CommandStep, InteractiveCommand, ObjectPickRef, PreviewWire};
use steerline_engine::free::{FreeSteer, Steering, NOT_REACHABLE};
use steerline_engine::line;
use steerline_engine::model_3d::VehicleModel;
use steerline_engine::path::{end_pose, length, Click, Solved};
use steerline_engine::simulation::SimulationOptions;
use steerline_engine::speed::speed_profile_capped;
use steerline_engine::vehicle::{RearSteering, Unit};
use steerline_engine::Vehicle;

use crate::clearance::{self, Clearance};
use crate::doc::Doc;
use crate::draw::{self, XDATA_APP};
use crate::geometry::{
    self, settle_from, Geometry, Settled, Simulation, PREVIEW_REACH, WARNING_COLOR,
};
use crate::mailbox::Ticket;
use crate::select_dialog::{Answer, SelectVehicleDialog};
use crate::stamp;
use crate::store::{self, Trajectory};
use crate::template::{
    entry_length, template_center, template_clicks, template_labels, written, Rect, Template,
};

/// Por qué no se simula una plantilla.
pub fn template_not_simulated() -> String {
    tr!("edit", "template-not-simulated")
}

/// Por qué no se simula una trayectoria con marcha atrás.
pub fn reverse_not_simulated() -> String {
    tr!("edit", "reverse-not-simulated")
}

/// Etiqueta del paso de deshacer de cada escritura de Steerline.
pub const UNDO_LABEL: &str = "Steerline";

/// Vuelve a dibujar `t`: dibuja su huella de nuevo (y su simulación, si
/// tiene), guarda el registro con el mismo id y las entidades nuevas, que
/// devuelve, y solo entonces borra las entidades que guardaba (las que aún
/// llevan su id). Avisa las entidades anteriores que OCS no quitó. No abre
/// un paso de deshacer: lo abre quien la llama.
///
/// Si algo falla, el dibujo queda como estaba: se quitan las entidades que
/// alcanzó a agregar y no se toca el registro ni las entidades anteriores.
///
/// Con lo que la revisión de choques no pudo comparar, un error por cada cosa.
pub fn redraw<D: Doc + ?Sized>(doc: &mut D, t: &Trajectory) -> Result<Trajectory, String> {
    let (drawn, unchecked) = draw_trajectory(doc, t, false)?;
    for error in &unchecked {
        doc.push_error(error);
    }
    Ok(drawn)
}

/// `redraw`, que devuelve lo que la revisión de choques no pudo comparar en vez de
/// decirlo. Con `must_compare`, una revisión que no puede comparar nada es un error y
/// no se dibuja nada; sin él, se dibuja la trayectoria sin marcas.
fn draw_trajectory<D: Doc + ?Sized>(
    doc: &mut D,
    t: &Trajectory,
    must_compare: bool,
) -> Result<(Trajectory, Vec<String>), String> {
    t.vehicle.validate().map_err(|e| {
        tr!(
            "edit",
            "invalid-vehicle-of-path",
            vehicle = t.vehicle.id.as_str(),
            path = t.id.as_str(),
            reason = crate::engine_text::vehicle_error(&e)
        )
    })?;
    if let Some((i, travel)) =
        geometry::first_too_long_from(&t.vehicle, t.start, t.start_steer(), &t.steps(), &t.trails)
    {
        return Err(tr!(
            "edit",
            "segment-too-long-in-path",
            path = t.id.as_str(),
            point = t.click_number(i),
            travel = crate::i18n::fixed(travel, 0)
        ));
    }
    // El estilo del dibujo se lee cada vez: sin él, todo va por capa.
    let style = crate::style::for_drawing(doc);
    let every = style.silhouettes_every;
    let mut geometry = Geometry::with_silhouettes_every(t, every);
    // OCS cierra un complemento que pasa 30 s sin hablarle, y cada consulta le
    // renueva el plazo: en una línea de kilómetros, la huella que se dibuja y la
    // que se simula tardan varios segundos cada una.
    let _ = doc.insunits();
    // Una simulación con marcha atrás (un registro dañado: Simular no la
    // escribe y rehacer la trayectoria la borra) no impide dibujarla: se
    // quita, como un perfil que no se puede calcular.
    let dropped_simulation = t.simulation.is_some() && t.has_reverse();
    let mut simulation = match &t.simulation {
        Some(_) if dropped_simulation => None,
        Some(settings) => Some(Simulation::with_silhouettes_every(t, settings, every)?),
        None => None,
    };
    // Un perfil que no se puede calcular no impide dibujar la trayectoria:
    // se quita.
    let speeds = t.profile.as_ref().and_then(|profile| {
        let caps = crate::geometry::stopped_turn_caps(t, &profile.settings);
        speed_profile_capped(&geometry.path, &profile.settings, &caps).ok()
    });
    let dropped_profile = t.profile.is_some() && speeds.is_none();
    draw::ensure_layers(doc);

    let scale = 1.0 / t.meters_per_unit;
    let sheet = t.stamp.map_or_else(Vec::new, |at| {
        stamp::stamp_entities(
            &t.vehicle,
            stamp::stamp_settings(t).as_ref(),
            (at.x, at.y),
            &t.id,
            scale,
        )
    });
    let labels = t.template.as_ref().map_or_else(Vec::new, |template| {
        template_labels(
            &t.vehicle,
            template,
            template_center(&t.vehicle, t.start, template),
            &geometry.sweep,
            &geometry.frames,
            &t.id,
            scale,
        )
    });
    let mut profile = Vec::new();
    if let (Some(settings), Some(speeds)) = (&t.profile, &speeds) {
        // El nombre, como el resto del perfil, en el idioma de lo que se dibuja.
        let name = crate::i18n::drawing(|| crate::names::localized(&t.vehicle));
        profile =
            crate::profile::profile_entities(settings, speeds, &geometry.path, &name, &t.id, scale);
    }
    let review = t.clearance.as_ref().map(|clearance| {
        // La distancia no se escribe encima de la ficha ni de lo que ya está escrito.
        let mut taken: Vec<Rect> = stamp::area(&sheet, scale).into_iter().collect();
        taken.extend(written(&labels, scale));
        taken.extend(written(&profile, scale));
        clearance::review(doc, t, clearance, &geometry, simulation.as_ref(), &taken)
    });
    let mut review = review.unwrap_or_default();
    if must_compare && !review.compared() {
        return Err(review.errors.join(" "));
    }
    for (simulated, plan) in review.silhouettes.drain(..) {
        let stretches = simulation.iter_mut().flat_map(|s| &mut s.stretches);
        let plans = match simulated {
            None => Some(&mut geometry.plans),
            Some(k) => stretches.map(|s| &mut s.plans).nth(k),
        };
        if let Some(plans) = plans {
            plans.push(plan);
        }
    }

    let old: Vec<Handle> = t
        .entities
        .iter()
        .map(|&h| Handle::new(h))
        .filter(|&h| {
            doc.document()
                .get_entity(h)
                .and_then(store::id_of)
                .as_deref()
                == Some(t.id.as_str())
        })
        .collect();

    let front_wheels = draw::front_wheel_traces(&t.vehicle);
    let mut entities = draw::styled_entities(
        &geometry.sweep,
        &geometry.plans,
        &geometry.polylines,
        &geometry.arrows,
        &t.id,
        scale,
        &draw::Look {
            style: &style,
            front_wheels: &front_wheels,
        },
    );
    entities.extend(draw::miss_entities(
        &geometry.misses,
        &t.id,
        scale,
        &style.path,
    ));
    entities.extend(sheet);
    entities.extend(labels);
    if let Some(simulation) = &simulation {
        entities.extend(draw::simulation_entities(
            simulation,
            &t.id,
            scale,
            &style.simulation,
        ));
    }
    entities.extend(profile);
    let marks = review.marks(&t.id, scale);
    if !marks.is_empty() {
        draw::ensure_clash_layer(doc);
        entities.extend(marks);
    }
    if !review.outline.is_empty() {
        draw::ensure_clearance_layer(doc);
        entities.extend(draw::clearance_entities(
            doc.document(),
            &review.outline,
            &style.clearance,
            &t.id,
            scale,
        ));
    }
    // Los modelos 3D van en las posturas de las plantas (las de la
    // simulación, si la hay), sin las de «Siluetas cada X m» ni las de
    // Choques, y no pasan de `draw::MAX_MODEL_MESHES` mallas.
    if t.model_3d {
        let model = VehicleModel::new(&t.vehicle).ok_or_else(missing_height)?;
        draw::ensure_model_layer(doc);
        let plans: Vec<&geometry::PositionedPlan> = match &simulation {
            Some(simulation) => simulation.stretches.iter().flat_map(|s| &s.plans).collect(),
            None => geometry.plans.iter().collect(),
        };
        let (poses, _) = draw::model_poses(plans, model.meshes_per_pose());
        entities.extend(draw::model_entities(&model, &poses, &t.id, scale));
    }
    let count = entities.len();
    let handles: Vec<Handle> = doc
        .add_entities(entities)
        .into_iter()
        .filter(|h| !h.is_null())
        .collect();
    if handles.is_empty() || handles.len() != count {
        let left = remove_all(doc, &handles);
        return Err(format!(
            "{}{}",
            tr!(
                "edit",
                "not-all-added",
                added = handles.len(),
                count = count
            ),
            left_behind(left)
        ));
    }
    // Registra la aplicación STEERLINE en la tabla APPID (sin ella, la XDATA
    // se pierde al guardar el DWG): basta escribir el registro en una entidad.
    let mut tag = ExtendedDataRecord::new(XDATA_APP);
    tag.add_value(XDataValue::String(t.id.clone()));
    if !handles.iter().any(|&h| doc.write_record(h, tag.clone())) {
        doc.push_error(&tr!("edit", "appid-not-registered"));
    }

    // Se escribe siempre en el formato de este Steerline.
    let drawn = Trajectory {
        version: store::FORMAT_VERSION,
        entities: handles.iter().map(Handle::value).collect(),
        profile: if dropped_profile { None } else { t.profile },
        simulation: if dropped_simulation {
            None
        } else {
            t.simulation
        },
        ..t.clone()
    };
    if let Err(error) = store::save(doc, &drawn) {
        let left = remove_all(doc, &handles);
        return Err(format!(
            "{}{}",
            tr!(
                "edit",
                "path-not-saved",
                path = t.id.as_str(),
                error = error
            ),
            left_behind(left)
        ));
    }
    // El registro ya nombra las entidades nuevas: recién ahora se quitan las
    // anteriores.
    let refused = remove_all(doc, &old);
    if refused > 0 {
        doc.push_error(&tr!(
            "edit",
            "old-entities-left",
            refused = refused,
            count = old.len(),
            path = t.id.as_str()
        ));
    }
    Ok((drawn, review.errors))
}

/// Quita `handles` del dibujo; devuelve cuántas OCS no quitó.
fn remove_all<D: Doc + ?Sized>(doc: &mut D, handles: &[Handle]) -> usize {
    let removed = doc.remove_entities(handles.to_vec()).into_iter();
    handles.len() - removed.filter(|&removed| removed).count()
}

/// Lo que se agrega a un error cuando OCS no quitó `left` entidades que
/// Steerline alcanzó a agregar.
fn left_behind(left: usize) -> String {
    if left == 0 {
        String::new()
    } else {
        format!(" {}", tr!("edit", "added-entities-left", left = left))
    }
}

/// Lo que un comando de Steerline deja en el buzón para escribir en el dibujo.
// Un solo `Change` vive a la vez (en el buzón): no vale la pena encajonarlo.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum Change {
    /// Una trayectoria nueva: toma el primer id libre al escribirse.
    New(Trajectory),
    /// La trayectoria nueva de `vehicle` por el objeto `line` del dibujo, desde
    /// su extremo más cercano a `near` (`follow::trajectory`).
    Follow {
        line: Handle,
        near: [f64; 3],
        vehicle: steerline_engine::Vehicle,
    },
    /// Rehace la trayectoria guardada `before` como `after`, con el mismo id.
    Redo {
        before: Trajectory,
        after: Trajectory,
    },
    /// Quita la trayectoria guardada: sus entidades y su registro.
    Delete(Trajectory),
    /// Rehace la trayectoria guardada sin su último tramo.
    RemoveLast(Trajectory),
    /// Alterna las mallas sobre el resultado que ya tiene la trayectoria.
    ToggleModel(Trajectory),
    /// Pone (o mueve) la ficha de la trayectoria guardada `before` en `at`
    /// (metros) y la rehace con ella.
    Stamp { before: Trajectory, at: Click },
    /// Simula la trayectoria guardada `before` con `settings` y la rehace
    /// con su simulación (la que tenía se reemplaza).
    Simulate {
        before: Trajectory,
        settings: FreeSteer,
        options: SimulationOptions,
    },
    /// Pone (o reemplaza) el perfil de velocidad de la trayectoria guardada
    /// `before` y la rehace con él.
    Profile {
        before: Trajectory,
        profile: crate::profile::Profile,
    },
    /// Compara la trayectoria guardada `before` con lo que dice `clearance` y la rehace
    /// con sus marcas, en lugar de las que tenía; sin ella, se las quita. Una que no
    /// tiene nada que comparar no cambia nada. El dibujo la recuerda como la última.
    Clearance {
        before: Trajectory,
        clearance: Option<Clearance>,
    },
    /// Lo que se aceptó en el cuadro «Configuración de Steerline»
    /// (`STLN SETTINGS` y `STLN STYLE`): las unidades de las
    /// trayectorias nuevas, la norma de la fricción lateral y el estilo del
    /// dibujo (`None`: como están). Se escribe solo lo que cambia: las
    /// unidades y la norma no redibujan nada (cada simulación y cada perfil
    /// guardan la suya); un estilo nuevo se guarda y redibuja todas las
    /// trayectorias del dibujo.
    Settings {
        units: Option<crate::units::Choice>,
        standard: Option<steerline_engine::side_friction::Standard>,
        style: Option<crate::style::Style>,
    },
}

/// Escribe `change` en el dibujo, en un solo paso de deshacer. Si la
/// trayectoria que cambia ya no es la que se eligió (su registro cambió o
/// ya no está), no escribe nada. Devuelve la trayectoria dibujada (ninguna
/// al borrar).
pub fn apply<D: Doc + ?Sized>(doc: &mut D, change: Change) -> Result<Option<Trajectory>, String> {
    match change {
        Change::Follow {
            line,
            near,
            vehicle,
        } => {
            let t = crate::follow::trajectory(doc, line, near, vehicle)?;
            apply(doc, Change::New(t))
        }
        Change::New(t) => {
            let t = Trajectory {
                id: store::new_id(doc),
                entities: Vec::new(),
                ..t
            };
            let drawn = in_undo_group(doc, |doc| redraw(doc, &t))?;
            Ok(Some(drawn))
        }
        Change::Redo { before, after } => {
            unchanged(doc, &before)?;
            let mut after = Trajectory {
                id: before.id.clone(),
                version: store::FORMAT_VERSION,
                entities: before.entities.clone(),
                // Cambiar la trayectoria borra su simulación.
                simulation: None,
                simulation_options: SimulationOptions::default(),
                ..after
            };
            if after.model_3d && !complete_heights(&mut after.vehicle) {
                after.model_3d = false;
            }
            let drawn = in_undo_group(doc, |doc| redraw(doc, &after))?;
            Ok(Some(drawn))
        }
        Change::ToggleModel(before) => {
            unchanged(doc, &before)?;
            let mut after = Trajectory {
                version: store::FORMAT_VERSION,
                model_3d: !before.model_3d,
                ..before
            };
            if after.model_3d && !complete_heights(&mut after.vehicle) {
                return Err(missing_height());
            }
            let drawn = in_undo_group(doc, |doc| redraw(doc, &after))?;
            Ok(Some(drawn))
        }
        Change::Stamp { before, at } => {
            unchanged(doc, &before)?;
            let after = Trajectory {
                version: store::FORMAT_VERSION,
                stamp: Some(at),
                ..before.clone()
            };
            let drawn = in_undo_group(doc, |doc| redraw(doc, &after))?;
            Ok(Some(drawn))
        }
        Change::RemoveLast(before) => {
            unchanged(doc, &before)?;
            let mut after = Trajectory {
                version: store::FORMAT_VERSION,
                ..before.clone()
            };
            // Quita el último clic del usuario entero: todos los puntos de su
            // rastro, desde el nodo anterior.
            let ends = after.node_ends();
            if let Some(&previous) = ends.len().checked_sub(2).and_then(|i| ends.get(i)) {
                after.truncate_steps(previous + 1);
            }
            after.template = None;
            after.simulation = None;
            let drawn = in_undo_group(doc, |doc| redraw(doc, &after))?;
            Ok(Some(drawn))
        }
        Change::Profile { before, profile } => {
            unchanged(doc, &before)?;
            if before.has_reverse() {
                return Err(crate::profile::reverse_no_profile());
            }
            let after = Trajectory {
                version: store::FORMAT_VERSION,
                profile: Some(profile),
                ..before.clone()
            };
            let drawn = in_undo_group(doc, |doc| {
                let drawn = redraw(doc, &after)?;
                keep_standard(doc, profile.settings.standard)?;
                Ok::<_, String>(drawn)
            })?;
            Ok(Some(drawn))
        }
        Change::Clearance { before, clearance } => {
            unchanged(doc, &before)?;
            let after = Trajectory {
                version: store::FORMAT_VERSION,
                clearance: clearance.clone(),
                ..before
            };
            let (drawn, unchecked) = in_undo_group(doc, |doc| {
                let drawn = draw_trajectory(doc, &after, clearance.is_some())?;
                if let Some(clearance) = &clearance {
                    clearance::save(doc, clearance)
                        .map_err(|error| tr!("edit", "settings-not-saved", error = error))?;
                }
                Ok::<_, String>(drawn)
            })?;
            for error in &unchecked {
                doc.push_error(error);
            }
            Ok(Some(drawn))
        }
        Change::Simulate {
            before,
            settings,
            options,
        } => {
            unchanged(doc, &before)?;
            if before.template.is_some() {
                return Err(template_not_simulated());
            }
            if before.has_reverse() {
                return Err(reverse_not_simulated());
            }
            let after = Trajectory {
                version: store::FORMAT_VERSION,
                simulation: Some(settings),
                simulation_options: options,
                ..before.clone()
            };
            let drawn = in_undo_group(doc, |doc| {
                let drawn = redraw(doc, &after)?;
                keep_standard(doc, settings.standard)?;
                Ok::<_, String>(drawn)
            })?;
            Ok(Some(drawn))
        }
        Change::Delete(before) => {
            unchanged(doc, &before)?;
            in_undo_group(doc, |doc| erase(doc, &before))?;
            Ok(None)
        }
        Change::Settings {
            units,
            standard,
            style,
        } => {
            // Lo que no cambia no se escribe: sin cambios, el dibujo no queda
            // modificado.
            let units = units.filter(|&choice| crate::units::load(doc).ok() != Some(choice));
            let standard = standard
                .filter(|&chosen| crate::standard::load(doc).ok().flatten() != Some(chosen));
            let style = style.filter(|style| !crate::style::is_current(doc, style));
            if let Some(problem) = style.as_ref().and_then(|s| s.problem()) {
                return Err(tr!("edit", "style-not-applied", problem = problem));
            }
            if units.is_none() && standard.is_none() && style.is_none() {
                return Ok(None);
            }
            let failed = in_undo_group(doc, |doc| {
                if let Some(choice) = units {
                    crate::units::save(doc, choice)
                        .map_err(|error| tr!("edit", "settings-not-saved", error = error))?;
                    // Antes de cerrar el paso de deshacer, para que rehacerlo
                    // también deje el dibujo modificado.
                    doc.mark_modified();
                }
                if let Some(chosen) = standard {
                    crate::standard::save(doc, chosen)
                        .map_err(|error| tr!("edit", "settings-not-saved", error = error))?;
                    doc.mark_modified();
                }
                match &style {
                    Some(style) => restyle(doc, style),
                    None => Ok(Vec::new()),
                }
            })?;
            for error in &failed {
                doc.push_error(error);
            }
            Ok(None)
        }
    }
}

/// Guarda `style` en el dibujo y redibuja con él cada trayectoria que sigue
/// dibujada (alguna de sus entidades está en el dibujo). Devuelve un error
/// por cada una que no pudo redibujar, que queda como estaba, y por cada cosa que
/// sus revisiones de choques no pudieron comparar, una vez aunque falte en varias.
/// Si el estilo no se puede guardar, no redibuja nada.
fn restyle<D: Doc + ?Sized>(
    doc: &mut D,
    style: &crate::style::Style,
) -> Result<Vec<String>, String> {
    if let Some(problem) = style.problem() {
        return Err(tr!("edit", "style-not-applied", problem = problem));
    }
    crate::style::save(doc, style)
        .map_err(|error| tr!("edit", "style-not-saved", error = error))?;
    let mut failed = Vec::new();
    for id in store::ids(doc) {
        match store::load(doc, &id) {
            Ok(t) if still_drawn(doc, &t) => match draw_trajectory(doc, &t, false) {
                Ok((_, unchecked)) => {
                    for error in unchecked {
                        if !failed.contains(&error) {
                            failed.push(error);
                        }
                    }
                }
                Err(error) => failed.push(error),
            },
            Ok(_) => {}
            Err(error) => failed.push(tr!(
                "edit",
                "not-redrawn",
                path = id.as_str(),
                reason = error
            )),
        }
    }
    Ok(failed)
}

/// Si alguna de las entidades de `t` sigue en el dibujo con su id: una
/// trayectoria cuyas entidades se borraron a mano no se vuelve a dibujar.
fn still_drawn<D: Doc + ?Sized>(doc: &D, t: &Trajectory) -> bool {
    t.entities.iter().any(|&h| {
        doc.document()
            .get_entity(Handle::new(h))
            .and_then(store::id_of)
            .as_deref()
            == Some(t.id.as_str())
    })
}

/// Guarda en el dibujo la norma `standard` de la simulación o el perfil que
/// se aceptó, si el dibujo todavía no tiene una: desde ahí, el dibujo la
/// conserva aunque cambie la predeterminada del usuario. Una norma guardada,
/// o un registro que no se puede leer, no se tocan.
fn keep_standard<D: Doc + ?Sized>(
    doc: &mut D,
    standard: steerline_engine::side_friction::Standard,
) -> Result<(), String> {
    if crate::standard::load(doc) == Ok(None) {
        crate::standard::save(doc, standard)
            .map_err(|error| tr!("edit", "settings-not-saved", error = error))?;
    }
    Ok(())
}

fn in_undo_group<D: Doc + ?Sized, T>(doc: &mut D, write: impl FnOnce(&mut D) -> T) -> T {
    doc.begin_undo_group(UNDO_LABEL);
    let out = write(doc);
    doc.end_undo_group();
    out
}

/// Comprueba que el registro de `before` siga diciendo lo mismo que cuando
/// se eligió la trayectoria.
fn unchanged<D: Doc + ?Sized>(doc: &D, before: &Trajectory) -> Result<(), String> {
    match store::load(doc, &before.id) {
        Ok(now) if now == *before => Ok(()),
        Ok(_) => Err(tr!("edit", "path-changed", path = before.id.as_str())),
        Err(error) => Err(tr!(
            "edit",
            "path-unreadable",
            path = before.id.as_str(),
            error = error
        )),
    }
}

/// Quita las entidades que llevan el id de `t` y después su registro. Si OCS
/// no quita alguna, el registro se conserva para poder borrarla de nuevo.
fn erase<D: Doc + ?Sized>(doc: &mut D, t: &Trajectory) -> Result<(), String> {
    let own: Vec<Handle> = doc
        .document()
        .entities()
        .filter(|e| store::id_of(e).as_deref() == Some(t.id.as_str()))
        .map(|e| e.common().handle)
        .collect();
    let refused = remove_all(doc, &own);
    if refused > 0 {
        return Err(tr!(
            "edit",
            "entities-left",
            refused = refused,
            count = own.len(),
            path = t.id.as_str()
        ));
    }
    store::remove(doc, &t.id).map_err(|error| {
        tr!(
            "edit",
            "record-not-removed",
            path = t.id.as_str(),
            error = error
        )
    })
}

/// La trayectoria `id` guardada en `doc`, con un vehículo válido, o por qué
/// no se puede leer.
fn read<D: Doc + ?Sized>(doc: &D, id: &str) -> Result<Trajectory, String> {
    store::load(doc, id)
        .and_then(|t| {
            t.vehicle
                .validate()
                .map(|()| t)
                .map_err(|e| crate::engine_text::vehicle_error(&e))
        })
        .map_err(|reason| {
            tr!(
                "edit",
                "path-unreadable-because",
                path = id,
                reason = reason
            )
        })
}

/// Las trayectorias del dibujo y, por cada entidad que lleva la XDATA
/// `STEERLINE` (`store::id_of`), la trayectoria a la que pertenece. Se leen
/// en `dispatch`, porque un comando interactivo no tiene el dibujo a mano
/// al elegir.
#[derive(Debug, Clone, Default)]
pub struct Catalog {
    owners: HashMap<u64, String>,
    trajectories: HashMap<String, Trajectory>,
}

impl Catalog {
    /// Lee las trayectorias de `doc`; da error por las que no se pueden leer.
    pub fn load<D: Doc + ?Sized>(doc: &mut D) -> Catalog {
        let tagged: Vec<(u64, String)> = doc
            .document()
            .entities()
            .filter_map(|e| store::id_of(e).map(|id| (e.common().handle.value(), id)))
            .collect();
        let mut catalog = Catalog::default();
        let mut unreadable: Vec<String> = Vec::new();
        for (_, id) in &tagged {
            if catalog.trajectories.contains_key(id) || unreadable.contains(id) {
                continue;
            }
            match read(doc, id) {
                Ok(t) => {
                    catalog.trajectories.insert(id.clone(), t);
                }
                Err(error) => {
                    doc.push_error(&error);
                    unreadable.push(id.clone());
                }
            }
        }
        catalog.owners = tagged
            .into_iter()
            .filter(|(_, id)| catalog.trajectories.contains_key(id))
            .collect();
        catalog
    }

    /// Solo la trayectoria `id` de `doc`, como la lee `load`, sin leer las
    /// demás (ni repetir sus avisos): no está si ninguna entidad del dibujo
    /// lleva su id, y no sirve si su registro no se puede leer.
    pub fn load_one<D: Doc + ?Sized>(doc: &D, id: &str) -> Result<Trajectory, String> {
        let drawn = doc
            .document()
            .entities()
            .any(|e| store::id_of(e).is_some_and(|tagged| tagged == id));
        if !drawn {
            return Err(tr!("edit", "no-such-path", path = id));
        }
        read(doc, id)
    }

    /// Lee las trayectorias de `doc`, o dice que no hay ninguna.
    pub fn load_some<D: Doc + ?Sized>(doc: &mut D) -> Result<Catalog, String> {
        let catalog = Catalog::load(doc);
        if catalog.trajectories.is_empty() {
            return Err(tr!("edit", "no-paths"));
        }
        Ok(catalog)
    }

    /// Una trayectoria cualquiera del catálogo.
    pub fn any(&self) -> Option<&Trajectory> {
        self.trajectories.values().next()
    }

    /// La trayectoria a la que pertenece la entidad `handle`, o por qué no
    /// sirve. Una entidad con el id de una trayectoria que su registro no
    /// nombra es una copia pegada (del mismo dibujo o de otro): nunca cambia
    /// ni borra la trayectoria original.
    pub fn picked(&self, handle: Handle) -> Result<&Trajectory, String> {
        let t = self
            .owners
            .get(&handle.value())
            .and_then(|id| self.trajectories.get(id))
            .ok_or_else(not_steerline)?;
        if !t.entities.contains(&handle.value()) {
            return Err(tr!("edit", "pasted-copy", path = t.id.as_str()));
        }
        Ok(t)
    }

    /// La trayectoria de las entidades `handles` (lo seleccionado en OCS), si
    /// es una sola: ninguna si ninguna es de una trayectoria o son de más de
    /// una. Como en `picked`, una copia pegada no cuenta.
    pub fn selected(&self, handles: &[Handle]) -> Option<&Trajectory> {
        let mut found: Option<&Trajectory> = None;
        for handle in handles {
            let owner = self
                .owners
                .get(&handle.value())
                .and_then(|id| self.trajectories.get(id))
                .filter(|t| t.entities.contains(&handle.value()));
            let Some(t) = owner else {
                continue;
            };
            if found.is_some_and(|f| f.id != t.id) {
                return None;
            }
            found = Some(t);
        }
        found
    }
}

/// Error al elegir algo que no es de una trayectoria.
pub fn not_steerline() -> String {
    tr!("edit", "not-steerline")
}
/// Error al dar un punto cuando se pide elegir una entidad.
pub(crate) fn pick_an_entity() -> String {
    tr!("common", "pick-an-entity")
}
/// Radio, en metros, de las marcas de los puntos al elegir cuál mover.
const NODE_MARK: f64 = 0.5;

/// La solicitud `ask`, con el aviso del último paso delante si lo hay.
pub(crate) fn asking(note: &Option<String>, ask: &str) -> String {
    match note {
        Some(note) => format!("{note} {ask}"),
        None => ask.to_string(),
    }
}

/// Por qué no se llega al punto que se movió, por el motivo `reason` con
/// que el motor rechaza su clic.
fn unreachable(reason: &str) -> String {
    match reason {
        steerline_engine::path::BEHIND => tr!("edit", "point-behind"),
        steerline_engine::path::TOO_CLOSE => tr!("edit", "point-too-close"),
        NOT_REACHABLE => tr!("edit", "point-no-longer-reached"),
        steerline_engine::path::INSIDE_CIRCLE => tr!("edit", "point-inside-circle"),
        steerline_engine::reverse::AHEAD => tr!("edit", "point-ahead-of-rear-axle"),
        steerline_engine::reverse::INSIDE => tr!("edit", "point-inside-rear-circle"),
        _ => tr!("edit", "point-unreachable"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum EditStage {
    /// Elegir la trayectoria.
    Pick,
    /// Elegir el punto que se mueve.
    Node,
    /// Dar la nueva posición del punto.
    Position,
}

/// `STLN EDIT`: elegir una trayectoria, uno de sus puntos (el
/// inicial o un clic) y su nueva posición. Los clics se guardan y los
/// tramos se derivan de ellos: los clics siguientes conservan su posición y
/// se resuelven de nuevo desde el punto movido. Los que ya no se alcanzan se
/// saltan y quedan marcados (`Geometry::misses`). El punto inicial conserva
/// su dirección.
pub struct EditNodes {
    catalog: Catalog,
    stage: EditStage,
    /// La trayectoria elegida, tal como está guardada.
    picked: Option<Trajectory>,
    /// Recorrido simulado en la vista previa, en metros: el de la
    /// trayectoria elegida y `PREVIEW_REACH` más.
    reach: f64,
    /// Punto que se mueve: 0 es el inicial; k, el clic k.
    node: usize,
    note: Option<String>,
    ticket: Ticket<Change>,
}

/// A cuántos metros uno del otro dos puntos de una trayectoria se dibujan en el
/// mismo lugar (`nearest`).
const SAME_PLACE: f64 = 0.01;

/// Los puntos de `t` que se pueden mover: el inicial y cada clic del usuario
/// (no los puntos del rastro de un arrastre).
fn nodes(t: &Trajectory) -> Vec<Click> {
    std::iter::once(Click {
        x: t.start.x,
        y: t.start.y,
    })
    .chain(t.node_ends().into_iter().map(|i| t.clicks[i]))
    .collect()
}

/// El índice, entre los pasos de `t`, del punto `node` (un clic del usuario);
/// `None` para el punto inicial.
fn step_of(t: &Trajectory, node: usize) -> Option<usize> {
    let ends = t.node_ends();
    node.checked_sub(1).and_then(|k| ends.get(k).copied())
}

/// El punto de `t` más cercano a `at`. En una línea cerrada, el comienzo y el
/// final están en el mismo lugar: delante de él, por donde sale el vehículo, es
/// el comienzo, y detrás, por donde llega, el final.
fn nearest(t: &Trajectory, at: Click) -> usize {
    let distance = |c: &Click| (c.x - at.x).hypot(c.y - at.y);
    let nodes = nodes(t);
    let k = nodes
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| distance(a).total_cmp(&distance(b)))
        .map_or(0, |(i, _)| i);
    let (sin, cos) = t.start.heading.sin_cos();
    let behind = (at.x - t.start.x) * cos + (at.y - t.start.y) * sin < 0.0;
    let closes = |c: &Click| (c.x - t.start.x).hypot(c.y - t.start.y) < SAME_PLACE;
    match nodes.iter().skip(1).position(closes) {
        Some(last) if k == 0 && behind => last + 1,
        _ => k,
    }
}

/// Un círculo de `NODE_MARK` en cada punto de `t` (los de `nodes`), con el
/// más cercano a `cursor` en `WARNING_COLOR`: lo que se elige con un clic.
/// Lo usan `EDIT`, al elegir el punto que se mueve, y `UNCOUPLE`.
fn node_marks(t: &Trajectory, cursor: Click) -> Vec<PreviewWire> {
    let scale = 1.0 / t.meters_per_unit;
    let drawing = |c: &Click| [c.x * scale, c.y * scale, 0.0];
    let closest = nearest(t, cursor);
    nodes(t)
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let color = (i == closest).then_some(WARNING_COLOR);
            PreviewWire::circle(drawing(c), NODE_MARK * scale, color)
        })
        .collect()
}

/// La solicitud de la nueva posición del punto `node` (0 es el inicial).
fn new_position(node: usize) -> String {
    if node == 0 {
        tr!("edit", "new-start-position")
    } else {
        tr!("edit", "new-point-position", point = node)
    }
}

impl EditNodes {
    pub fn start<D: Doc + ?Sized>(
        doc: &mut D,
        ticket: Ticket<Change>,
    ) -> Result<EditNodes, String> {
        Ok(EditNodes {
            catalog: Catalog::load_some(doc)?,
            stage: EditStage::Pick,
            picked: None,
            reach: 0.0,
            node: 0,
            note: None,
            ticket,
        })
    }

    /// `t` con el punto `self.node` en `click`, y sus clics resueltos de nuevo.
    fn moved(&self, t: &Trajectory, click: Click) -> (Trajectory, Settled) {
        let after = self.with_moved(t, click);
        let settled = settle_from(
            &after.vehicle,
            after.start,
            after.start_steer(),
            &after.steps(),
            &after.trails,
        );
        (after, settled)
    }

    /// `t` con el punto `self.node` en `click`, sin resolver sus clics. Una línea
    /// que se sigue se acorta hasta él.
    fn with_moved(&self, t: &Trajectory, click: Click) -> Trajectory {
        let mut after = t.clone();
        if self.node == 0 {
            // Las unidades de una trayectoria que sigue a otra se mueven con
            // el inicio, sin girar.
            let (dx, dy) = (click.x - after.start.x, click.y - after.start.y);
            after.start.x = click.x;
            after.start.y = click.y;
            for unit in &mut after.initial_units {
                unit[0] += dx;
                unit[1] += dy;
            }
        } else if let Some(step) = step_of(&after, self.node) {
            after.clicks[step] = click;
        }
        // Las líneas que llegan a ese punto o salen de él.
        let to = step_of(&after, self.node);
        for i in to.into_iter().chain([to.map_or(0, |i| i + 1)]) {
            if after.steering.get(i) == Some(&Steering::Line) {
                let start = Click {
                    x: after.start.x,
                    y: after.start.y,
                };
                let from = i.checked_sub(1).map_or(start, |b| after.clicks[b]);
                if let Some(trail) = after.trails.get_mut(i) {
                    *trail = line::trimmed(trail, from, after.clicks[i]);
                }
            }
        }
        // Desde un comienzo nuevo, el vehículo parte con la dirección que lleva
        // ahí la línea.
        if self.node == 0 && after.steering.first() == Some(&Steering::Line) {
            let trail = geometry::trail_of(&after.trails, 0).iter().copied();
            let ahead: Vec<Click> = trail.chain([after.clicks[0]]).take(2).collect();
            if let [a, b] = ahead[..] {
                after.start.heading = (b.y - a.y).atan2(b.x - a.x);
            }
        }
        after
    }

    fn place(&mut self, t: Trajectory, click: Click) -> CommandStep {
        let (mut after, settled) = self.moved(&t, click);
        if let Some(why) = crate::follow::broken(&after, &settled.dropped) {
            self.note = Some(why);
            return CommandStep::NeedPoint;
        }
        let own = step_of(&t, self.node);
        if let Some(&(_, reason)) = settled.dropped.iter().find(|(i, _)| Some(*i) == own) {
            self.note = Some(unreachable(reason));
            return CommandStep::NeedPoint;
        }
        if settled.steps.is_empty() {
            self.note = Some(tr!("edit", "no-segment-left"));
            return CommandStep::NeedPoint;
        }
        if let Some((i, travel)) = geometry::first_too_long_from(
            &after.vehicle,
            after.start,
            after.start_steer(),
            &after.steps(),
            &after.trails,
        ) {
            self.note = Some(tr!(
                "edit",
                "segment-would-be-too-long",
                point = after.click_number(i),
                travel = crate::i18n::fixed(travel, 0)
            ));
            return CommandStep::NeedPoint;
        }
        after.template = None;
        self.ticket.post(Change::Redo { before: t, after })
    }

    fn preview(&self, t: &Trajectory, cursor: Click) -> Vec<PreviewWire> {
        let scale = 1.0 / t.meters_per_unit;
        match self.stage {
            EditStage::Pick => Vec::new(),
            EditStage::Node => node_marks(t, cursor),
            EditStage::Position => {
                // Una sola vuelta por los clics, como al dibujarla
                // (`geometry::walk`): da el recorrido, sin los clics que ya no
                // se alcanzan, y cómo parte y se resuelve el que se mueve.
                let after = self.with_moved(t, cursor);
                let (steps, nodes) = (after.steps(), after.node_ends());
                let walked = geometry::walk(
                    &after.vehicle,
                    after.start,
                    after.start_steer(),
                    &steps,
                    &after.trails,
                );
                let path = geometry::walked_path(after.start, &walked);
                // El punto de desenganche, en el final de su clic si se sigue
                // conduciendo, como al dibujarla: desde ahí, el tractor solo.
                let cut = after
                    .uncoupled_at
                    .and_then(|k| geometry::cut_from(&geometry::walked_ends(&walked, &nodes), k));
                let mut wires = geometry::bounded_wires_from(
                    &after.vehicle,
                    crate::drive::DEFAULT_FRAME_EVERY,
                    scale,
                    &path,
                    self.reach,
                    &[],
                    after.initial_poses().as_deref(),
                    cut,
                );
                // Los otros clics que el movimiento deja sin alcanzar.
                let own = step_of(&after, self.node);
                let lost = geometry::misses(&after.vehicle, &steps, &walked, &nodes);
                wires.extend(lost.iter().filter(|m| Some(m.step) != own).map(|m| {
                    let [from, to] =
                        [m.from, (m.click.x, m.click.y)].map(|(x, y)| [x * scale, y * scale, 0.0]);
                    PreviewWire::line(from, to, Some(WARNING_COLOR))
                }));
                if let Some(index) = own {
                    let (at, steer, solved) = {
                        let w = &walked[index];
                        (w.at, w.steer, &w.solved)
                    };
                    // El clic que se mueve, con su modo: libre o arco.
                    let step = (cursor, steps[index].1);
                    // La línea roja hacia un punto que no se alcanza sale del
                    // punto guía: en marcha atrás, el eje trasero.
                    let mark_from = match solved {
                        Solved::Rejected(_) if step.1.is_reverse() => {
                            after.vehicle.reverse_guide(at, steer)
                        }
                        // De una línea, solo lo que falta para llegar.
                        Solved::Clamped { segments, .. } if step.1 == Steering::Line => {
                            end_pose(at, segments)
                        }
                        _ => at,
                    };
                    let solved = match solved {
                        Solved::Clamped { .. } if step.1 == Steering::Line => {
                            &Solved::Rejected(line::LOST)
                        }
                        solved => solved,
                    };
                    wires.extend(geometry::click_wires(mark_from, cursor, solved, scale));
                }
                wires
            }
        }
    }
}

impl InteractiveCommand for EditNodes {
    fn prompt(&self) -> String {
        let ask = match self.stage {
            EditStage::Pick => tr!("edit", "pick-path-to-edit"),
            EditStage::Node => tr!("edit", "pick-point-to-move"),
            EditStage::Position => new_position(self.node),
        };
        asking(&self.note, &ask)
    }

    fn on_point(&mut self, pt: [f64; 3]) -> CommandStep {
        self.note = None;
        let Some(t) = self.picked.clone() else {
            self.note = Some(pick_an_entity());
            return CommandStep::NeedPoint;
        };
        let Some(click) = crate::units::in_metres(pt, t.meters_per_unit) else {
            self.note = Some(tr!("common", "point-not-valid"));
            return CommandStep::NeedPoint;
        };
        match self.stage {
            EditStage::Pick => {
                self.note = Some(pick_an_entity());
                CommandStep::NeedPoint
            }
            EditStage::Node => {
                self.node = nearest(&t, click);
                self.stage = EditStage::Position;
                CommandStep::NeedPoint
            }
            EditStage::Position => self.place(t, click),
        }
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::Cancel
    }

    fn needs_object_pick(&self) -> bool {
        self.stage == EditStage::Pick
    }

    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        self.note = None;
        if self.stage == EditStage::Pick {
            match self.catalog.picked(handle).cloned() {
                Ok(t) => {
                    let path = geometry::trajectory_path(&t);
                    self.reach = path.segments.iter().map(length).sum::<f64>() + PREVIEW_REACH;
                    self.picked = Some(t);
                    self.stage = EditStage::Node;
                }
                Err(why) => self.note = Some(why),
            }
        }
        CommandStep::NeedPoint
    }

    fn on_object_pick_ref(&mut self, pick: ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }

    fn on_cursor_move(&mut self, pt: [f64; 3]) -> Vec<PreviewWire> {
        let Some(t) = &self.picked else {
            return Vec::new();
        };
        match crate::units::in_metres(pt, t.meters_per_unit) {
            Some(cursor) => self.preview(t, cursor),
            None => Vec::new(),
        }
    }
}

/// Lo que espera `STLN VEHICLE`.
enum Waiting {
    /// La biblioteca abierta, para elegir el vehículo nuevo.
    Library(Box<SelectVehicleDialog>),
    /// La trayectoria a rehacer con este vehículo.
    Path(Vehicle),
}

/// `STLN VEHICLE [id]`: rehacer una trayectoria con otro vehículo (en
/// el registro queda una copia completa de sus medidas), por los mismos
/// clics, que se resuelven de nuevo con el largo y el radio mínimo del
/// vehículo nuevo; los que no alcanza se saltan y quedan marcados
/// (`Geometry::misses`). Sin `id` (el botón «Cambiar vehículo»), el vehículo se
/// elige primero en la biblioteca, el cuadro con que empieza el comando.
/// Después se rehace la trayectoria que estaba seleccionada al empezar o, si
/// no había una sola, la que se elija.
pub struct ChangeVehicle {
    waiting: Waiting,
    /// La trayectoria seleccionada en OCS al empezar el comando.
    selected: Option<Trajectory>,
    catalog: Catalog,
    note: Option<String>,
    ticket: Ticket<Change>,
}

impl ChangeVehicle {
    /// Con `vehicle` ya elegido (`STLN VEHICLE <id>`): pide la
    /// trayectoria.
    pub fn start<D: Doc + ?Sized>(
        doc: &mut D,
        vehicle: Vehicle,
        ticket: Ticket<Change>,
    ) -> Result<ChangeVehicle, String> {
        vehicle.validate().map_err(|e| {
            tr!(
                "edit",
                "invalid-vehicle",
                vehicle = vehicle.id.as_str(),
                reason = crate::engine_text::vehicle_error(&e)
            )
        })?;
        Ok(ChangeVehicle {
            catalog: Catalog::load_some(doc)?,
            waiting: Waiting::Path(vehicle),
            selected: None,
            note: None,
            ticket,
        })
    }

    /// Con la biblioteca `library` abierta (`STLN VEHICLE`): el
    /// vehículo que se elija en ella rehace la trayectoria seleccionada en
    /// `doc`, si hay una sola, o la que se elija después.
    pub fn choosing<D: Doc + ?Sized>(
        doc: &mut D,
        library: SelectVehicleDialog,
        ticket: Ticket<Change>,
    ) -> Result<ChangeVehicle, String> {
        let catalog = Catalog::load_some(doc)?;
        let selected = catalog.selected(&doc.selection()).cloned();
        Ok(ChangeVehicle {
            catalog,
            waiting: Waiting::Library(Box::new(library)),
            selected,
            note: None,
            ticket,
        })
    }

    /// Rehace `t` con el vehículo elegido, o deja por qué no y sigue pidiendo
    /// una trayectoria.
    fn redo(&mut self, t: Trajectory) -> CommandStep {
        let Waiting::Path(vehicle) = &self.waiting else {
            return CommandStep::NeedPoint;
        };
        match redo_with(vehicle, t, false) {
            Ok(change) => self.ticket.post(change),
            Err(why) => {
                self.note = Some(why);
                CommandStep::NeedPoint
            }
        }
    }
}

/// Una consigna nueva gira las ruedas sin desplazar la unidad ni sus enganches.
fn same_unit_for_start(previous: &Unit, next: &Unit) -> bool {
    if previous == next {
        return true;
    }
    let mut previous = previous.clone();
    let updated = match next.rear_steering {
        Some(RearSteering::CounterPhase { enabled, .. }) => previous.set_counterphase(enabled),
        Some(RearSteering::Manual { angle, .. }) => previous.set_manual_rear_steer(angle),
        Some(
            RearSteering::RearOnly
            | RearSteering::SkidSteer
            | RearSteering::ArticulatedSymmetric { .. }
            | RearSteering::ArticulatedFrontSteer { .. }
            | RearSteering::ByArticulation { .. }
            | RearSteering::Reach { .. },
        )
        | None => return false,
    };
    updated.is_ok() && previous == *next
}

/// Las posturas iniciales (`Trajectory::initial_units`) de `t` rehecha con
/// `vehicle`. Se conservan las de las unidades delanteras que no cambian
/// (un vehículo igual salvo en sus unidades traseras, como el tractor de
/// uno articulado, parte como estaba); si cambia alguna, eran las de otro
/// vehículo y la trayectoria parte alineada.
fn initial_units_with(vehicle: &Vehicle, t: &Trajectory) -> Vec<[f64; 3]> {
    let n = vehicle.units.len();
    let same_front = t.initial_units.len() == t.vehicle.units.len()
        && n <= t.vehicle.units.len()
        && t.vehicle
            .units
            .iter()
            .zip(&vehicle.units)
            .all(|(old, new)| same_unit_for_start(old, new));
    if same_front {
        t.initial_units[..n].to_vec()
    } else {
        Vec::new()
    }
}

/// El cambio que rehace `t` con `vehicle`: sus clics se resuelven de nuevo
/// con el largo y el radio mínimo del vehículo nuevo y la marca se conserva;
/// una plantilla se calcula de nuevo. Los rectos de entrada y de salida de una
/// plantilla que el usuario no fijó siguen al vehículo nuevo; con `keep_turn`,
/// el de entrada conserva los metros que tenía con el vehículo anterior, para
/// que el giro no se mueva. El punto de desenganche
/// (`Trajectory::uncoupled_at`) se quita si `vehicle` no tiene remolque que
/// dejar. Una línea que se sigue la tiene que poder seguir `vehicle` entera.
/// `Err` es por qué no se puede.
fn redo_with(vehicle: &Vehicle, t: Trajectory, keep_turn: bool) -> Result<Change, String> {
    if let Some(template) = t.template {
        let template = if keep_turn {
            Template {
                entry: Some(entry_length(&t.vehicle, &template)),
                ..template
            }
        } else {
            template
        };
        let mut after = Trajectory {
            vehicle: vehicle.clone(),
            initial_units: initial_units_with(vehicle, &t),
            template: Some(template),
            ..t.clone()
        };
        after.set_steps(
            template_clicks(&after.vehicle, after.start, &template)
                .into_iter()
                .map(|c| (c, Steering::Arc))
                .collect(),
        );
        if vehicle.units.len() < 2 {
            after.uncoupled_at = None;
        }
        return Ok(Change::Redo { before: t, after });
    }
    let units = initial_units_with(vehicle, &t);
    let start_steer = store::start_steer(vehicle, t.start, &units);
    let settled = settle_from(vehicle, t.start, start_steer, &t.steps(), &t.trails);
    let mut after = Trajectory {
        vehicle: vehicle.clone(),
        initial_units: units,
        ..t.clone()
    };
    if let Some(why) = crate::follow::broken(&after, &settled.dropped) {
        return Err(why);
    }
    if settled.steps.is_empty() {
        return Err(tr!(
            "edit",
            "no-segment-with-vehicle",
            vehicle = vehicle.name.as_str(),
            path = t.id.as_str()
        ));
    }
    if vehicle.units.len() < 2 {
        after.uncoupled_at = None;
    }
    Ok(Change::Redo { before: t, after })
}

impl InteractiveCommand for ChangeVehicle {
    fn prompt(&self) -> String {
        match &self.waiting {
            Waiting::Library(library) => library.prompt(),
            Waiting::Path(vehicle) => asking(
                &self.note,
                &tr!(
                    "edit",
                    "pick-path-to-redo-with",
                    vehicle = vehicle.name.as_str(),
                    id = vehicle.id.as_str()
                ),
            ),
        }
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        if self.needs_object_pick() {
            self.note = Some(pick_an_entity());
        }
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::Cancel
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        match &self.waiting {
            Waiting::Library(library) => library.modal_dialog(),
            Waiting::Path(_) => None,
        }
    }

    fn on_dialog_action(&mut self, event: DialogEvent) -> DialogActionResponse {
        match &mut self.waiting {
            Waiting::Library(library) => library.on_dialog_action(event),
            Waiting::Path(_) => DialogActionResponse::None,
        }
    }

    fn on_dialog_response(&mut self, response: DialogResponse) -> CommandStep {
        let Waiting::Library(library) = &mut self.waiting else {
            return CommandStep::NeedPoint;
        };
        match library.answer(response) {
            Answer::Open => CommandStep::NeedPoint,
            Answer::Cancelled => CommandStep::Cancel,
            Answer::Chosen(vehicle) => {
                self.waiting = Waiting::Path(vehicle);
                match self.selected.take() {
                    Some(t) => self.redo(t),
                    None => CommandStep::NeedPoint,
                }
            }
        }
    }

    fn needs_object_pick(&self) -> bool {
        matches!(self.waiting, Waiting::Path(_))
    }

    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        if !self.needs_object_pick() {
            return CommandStep::NeedPoint;
        }
        self.note = None;
        let t = match self.catalog.picked(handle) {
            Ok(t) => t.clone(),
            Err(why) => {
                self.note = Some(why);
                return CommandStep::NeedPoint;
            }
        };
        self.redo(t)
    }

    fn on_object_pick_ref(&mut self, pick: ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }
}

/// Error de que la trayectoria elegida no tiene remolque.
pub fn no_trailer() -> String {
    tr!("edit", "no-trailer")
}

/// `STLN UNCOUPLE`: elegir una trayectoria de un vehículo articulado y el
/// punto donde se desengancha (el más cercano de los suyos, como en `EDIT`), que
/// tiene que alcanzar. El conjunto llega hasta ese punto, deja ahí sus remolques y
/// sigue solo el tractor. Nada se rehace: el vehículo y los clics quedan como
/// estaban y solo cambia `Trajectory::uncoupled_at`, en un solo paso de deshacer.
/// Desenganchar en el mismo punto no cambia nada; en otro, mueve el punto.
pub struct Uncouple {
    catalog: Catalog,
    /// La trayectoria elegida, tal como está guardada.
    picked: Option<Trajectory>,
    note: Option<String>,
    ticket: Ticket<Change>,
}

impl Uncouple {
    pub fn start<D: Doc + ?Sized>(doc: &mut D, ticket: Ticket<Change>) -> Result<Uncouple, String> {
        Ok(Uncouple {
            catalog: Catalog::load_some(doc)?,
            picked: None,
            note: None,
            ticket,
        })
    }
}

impl InteractiveCommand for Uncouple {
    fn prompt(&self) -> String {
        let ask = match self.picked {
            None => tr!("edit", "pick-path-to-uncouple"),
            Some(_) => tr!("edit", "pick-uncoupling-point"),
        };
        asking(&self.note, &ask)
    }

    fn on_point(&mut self, pt: [f64; 3]) -> CommandStep {
        self.note = None;
        let Some(t) = self.picked.clone() else {
            self.note = Some(pick_an_entity());
            return CommandStep::NeedPoint;
        };
        let Some(click) = crate::units::in_metres(pt, t.meters_per_unit) else {
            self.note = Some(tr!("common", "point-not-valid"));
            return CommandStep::NeedPoint;
        };
        let k = nearest(&t, click);
        if t.uncoupled_at == Some(k) {
            // Ya se desengancha ahí: no hay nada que escribir.
            return CommandStep::Done;
        }
        let after = Trajectory {
            uncoupled_at: Some(k),
            ..t.clone()
        };
        if geometry::cut_at(&after).is_none() {
            self.note = Some(tr!("edit", "point-no-longer-reached"));
            return CommandStep::NeedPoint;
        }
        self.ticket.post(Change::Redo { before: t, after })
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::Cancel
    }

    fn needs_object_pick(&self) -> bool {
        self.picked.is_none()
    }

    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        self.note = None;
        if self.picked.is_some() {
            return CommandStep::NeedPoint;
        }
        match self.catalog.picked(handle) {
            Ok(t) if t.vehicle.units.len() < 2 => self.note = Some(no_trailer()),
            Ok(t) => self.picked = Some(t.clone()),
            Err(why) => self.note = Some(why),
        }
        CommandStep::NeedPoint
    }

    fn on_object_pick_ref(&mut self, pick: ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }

    fn on_cursor_move(&mut self, pt: [f64; 3]) -> Vec<PreviewWire> {
        let Some(t) = &self.picked else {
            return Vec::new();
        };
        match crate::units::in_metres(pt, t.meters_per_unit) {
            Some(cursor) => node_marks(t, cursor),
            None => Vec::new(),
        }
    }
}

/// Error de que la trayectoria elegida no está desenganchada.
fn not_uncoupled() -> String {
    tr!("edit", "not-uncoupled")
}

/// El cambio que vuelve a enganchar `t`. Con punto de desenganche
/// (`Trajectory::uncoupled_at`), solo lo quita: nada se rehace. Una trayectoria
/// de antes, rehecha con el vehículo sin remolques (`names::is_uncoupled`: id
/// `{id}-sin-remolque` y la marca en el nombre), se rehace con el completo, que
/// se busca en `vehicles` por su id de biblioteca (`rejected` son los archivos
/// del usuario que se rechazaron, para el error); una plantilla conserva su
/// giro (`redo_with` con `keep_turn`). `Err` es por qué no se puede.
pub(crate) fn coupled(
    t: Trajectory,
    vehicles: &[Vehicle],
    rejected: &[String],
) -> Result<Change, String> {
    if t.uncoupled_at.is_some() {
        return Ok(Change::Redo {
            before: t.clone(),
            after: Trajectory {
                uncoupled_at: None,
                ..t
            },
        });
    }
    if !crate::names::is_uncoupled(&t.vehicle) {
        return Err(not_uncoupled());
    }
    let full = crate::find(vehicles, t.vehicle.catalogue_id())
        .map_err(|e| crate::not_found(e, rejected))?
        .clone();
    if full.units.len() < 2 {
        return Err(no_trailer());
    }
    redo_with(&full, t, true)
}

/// `STLN COUPLE`: elegir una trayectoria desenganchada y volver a enganchar su
/// remolque. Con un punto de desenganche, solo se quita; una de antes, rehecha
/// con el vehículo sin remolques, se rehace con el completo. Todo en un solo
/// paso de deshacer.
pub struct Couple {
    catalog: Catalog,
    /// Los vehículos de la biblioteca, donde se busca el completo.
    vehicles: Vec<Vehicle>,
    /// Por qué se rechazaron los archivos del usuario, ya redactado.
    rejected: Vec<String>,
    note: Option<String>,
    ticket: Ticket<Change>,
}

impl Couple {
    pub fn start<D: Doc + ?Sized>(
        doc: &mut D,
        vehicles: Vec<Vehicle>,
        rejected: Vec<String>,
        ticket: Ticket<Change>,
    ) -> Result<Couple, String> {
        Ok(Couple {
            catalog: Catalog::load_some(doc)?,
            vehicles,
            rejected,
            note: None,
            ticket,
        })
    }
}

impl InteractiveCommand for Couple {
    fn prompt(&self) -> String {
        asking(&self.note, &tr!("edit", "pick-path-to-couple"))
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        self.note = Some(pick_an_entity());
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::Cancel
    }

    fn needs_object_pick(&self) -> bool {
        true
    }

    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        self.note = None;
        let t = match self.catalog.picked(handle) {
            Ok(t) => t.clone(),
            Err(why) => {
                self.note = Some(why);
                return CommandStep::NeedPoint;
            }
        };
        match coupled(t, &self.vehicles, &self.rejected) {
            Ok(change) => self.ticket.post(change),
            Err(why) => {
                self.note = Some(why);
                CommandStep::NeedPoint
            }
        }
    }

    fn on_object_pick_ref(&mut self, pick: ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }
}

fn missing_height() -> String {
    tr!("edit", "missing-height")
}

fn complete_heights(vehicle: &mut Vehicle) -> bool {
    if vehicle.units.iter().all(|u| u.height.is_some()) {
        return true;
    }
    // Los DWG anteriores ya guardaron dimensiones en la trayectoria.
    // Recupera las cotas del catálogo cuando coincide el perfil original. Un
    // vehículo sin remolques (`{id}-sin-remolque`) las toma de la unidad
    // delantera de su completo.
    let Some(catalog) = steerline_engine::library::builtin()
        .into_iter()
        .find(|v| v.id == vehicle.catalogue_id())
        .and_then(|v| {
            if v.id == vehicle.id {
                Some(v)
            } else {
                v.without_trailers()
            }
        })
        .filter(|v| v.units.len() == vehicle.units.len())
    else {
        return false;
    };
    if !vehicle
        .units
        .iter()
        .zip(&catalog.units)
        .all(|(a, b)| (a.length - b.length).abs() < 1e-6 && (a.width - b.width).abs() < 1e-6)
    {
        return false;
    }
    for (unit, from_catalog) in vehicle.units.iter_mut().zip(catalog.units) {
        if unit.height.is_none() {
            unit.height = from_catalog.height;
        }
    }
    vehicle.units.iter().all(|u| u.height.is_some())
}

/// Estilo visual al dibujar modelos 3D: sombreado con las aristas visibles
/// de las mallas en negro (sus líneas de carrocería).
pub const SHADED_STYLE: &str = "VSCURRENT GOURAUDSHADEDWITHEDGES";

/// `STLN 3D`: dibuja o retira las mallas de una trayectoria.
pub struct ToggleModel {
    catalog: Catalog,
    note: Option<String>,
    ticket: Ticket<Change>,
}

impl ToggleModel {
    pub fn start<D: Doc + ?Sized>(doc: &mut D, ticket: Ticket<Change>) -> Result<Self, String> {
        Ok(Self {
            catalog: Catalog::load_some(doc)?,
            note: None,
            ticket,
        })
    }
}

impl InteractiveCommand for ToggleModel {
    fn prompt(&self) -> String {
        asking(&self.note, &tr!("common", "pick-the-path"))
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        self.note = Some(pick_an_entity());
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::Cancel
    }

    fn needs_object_pick(&self) -> bool {
        true
    }

    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        match self.catalog.picked(handle).cloned() {
            Ok(t) => {
                // Al dibujar los modelos (no al retirarlos), OCS pasa luego al
                // estilo sombreado con aristas: la línea siguiente del guion.
                let placing = !t.model_3d;
                match self.ticket.post(Change::ToggleModel(t)) {
                    CommandStep::Dispatch(line) if placing => CommandStep::Dispatch(format!(
                        "{line}
{SHADED_STYLE}"
                    )),
                    step => step,
                }
            }
            Err(why) => {
                self.note = Some(why);
                CommandStep::NeedPoint
            }
        }
    }

    fn on_object_pick_ref(&mut self, pick: ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }
}

/// `STLN DELETE`: quitar la trayectoria elegida, entidades y registro.
pub struct Delete {
    catalog: Catalog,
    note: Option<String>,
    ticket: Ticket<Change>,
}

impl Delete {
    pub fn start<D: Doc + ?Sized>(doc: &mut D, ticket: Ticket<Change>) -> Result<Delete, String> {
        Ok(Delete {
            catalog: Catalog::load_some(doc)?,
            note: None,
            ticket,
        })
    }
}

impl InteractiveCommand for Delete {
    fn prompt(&self) -> String {
        asking(&self.note, &tr!("edit", "pick-path-to-delete"))
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        self.note = Some(pick_an_entity());
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::Cancel
    }

    fn needs_object_pick(&self) -> bool {
        true
    }

    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        self.note = None;
        match self.catalog.picked(handle).cloned() {
            Ok(t) => self.ticket.post(Change::Delete(t)),
            Err(why) => {
                self.note = Some(why);
                CommandStep::NeedPoint
            }
        }
    }

    fn on_object_pick_ref(&mut self, pick: ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }
}

/// `STLN REMOVE`: quitar el último tramo de la trayectoria elegida (su último
/// clic, también si ya no se alcanza) y rehacerla con los que quedan. Una
/// trayectoria que quedaría sin ningún tramo no se acorta: se borra con
/// `STLN DELETE`.
pub struct RemoveLast {
    catalog: Catalog,
    note: Option<String>,
    ticket: Ticket<Change>,
}

impl RemoveLast {
    pub fn start<D: Doc + ?Sized>(
        doc: &mut D,
        ticket: Ticket<Change>,
    ) -> Result<RemoveLast, String> {
        Ok(RemoveLast {
            catalog: Catalog::load_some(doc)?,
            note: None,
            ticket,
        })
    }
}

impl InteractiveCommand for RemoveLast {
    fn prompt(&self) -> String {
        asking(&self.note, &tr!("common", "pick-the-path"))
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        self.note = Some(pick_an_entity());
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::Cancel
    }

    fn needs_object_pick(&self) -> bool {
        true
    }

    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        self.note = None;
        let before = match self.catalog.picked(handle) {
            Ok(t) => t.clone(),
            Err(why) => {
                self.note = Some(why);
                return CommandStep::NeedPoint;
            }
        };
        let ends = geometry::click_ends(&before);
        let kept = &ends[..ends.len().saturating_sub(1)];
        if kept.iter().all(Option::is_none) {
            self.note = Some(tr!("edit", "single-segment", path = before.id.as_str()));
            return CommandStep::NeedPoint;
        }
        self.ticket.post(Change::RemoveLast(before))
    }

    fn on_object_pick_ref(&mut self, pick: ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }
}

/// `STLN SHEET`: elegir una trayectoria y el punto donde va la ficha de
/// su vehículo (esquina inferior izquierda). Una trayectoria tiene una sola
/// ficha: pedirla de nuevo la mueve.
pub struct PlaceStamp {
    catalog: Catalog,
    /// La trayectoria elegida, tal como está guardada.
    picked: Option<Trajectory>,
    note: Option<String>,
    ticket: Ticket<Change>,
}

impl PlaceStamp {
    pub fn start<D: Doc + ?Sized>(
        doc: &mut D,
        ticket: Ticket<Change>,
    ) -> Result<PlaceStamp, String> {
        Ok(PlaceStamp {
            catalog: Catalog::load_some(doc)?,
            picked: None,
            note: None,
            ticket,
        })
    }
}

impl InteractiveCommand for PlaceStamp {
    fn prompt(&self) -> String {
        let ask = if self.picked.is_some() {
            tr!("edit", "sheet-point")
        } else {
            tr!("common", "pick-the-path")
        };
        asking(&self.note, &ask)
    }

    fn on_point(&mut self, pt: [f64; 3]) -> CommandStep {
        self.note = None;
        let Some(before) = self.picked.clone() else {
            self.note = Some(pick_an_entity());
            return CommandStep::NeedPoint;
        };
        // Se guarda en metros, como los clics.
        let Some(at) = crate::units::in_metres(pt, before.meters_per_unit) else {
            self.note = Some(tr!("common", "point-not-valid"));
            return CommandStep::NeedPoint;
        };
        self.ticket.post(Change::Stamp { before, at })
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::Cancel
    }

    fn needs_object_pick(&self) -> bool {
        self.picked.is_none()
    }

    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        self.note = None;
        if self.picked.is_none() {
            match self.catalog.picked(handle) {
                Ok(t) => self.picked = Some(t.clone()),
                Err(why) => self.note = Some(why),
            }
        }
        CommandStep::NeedPoint
    }

    fn on_object_pick_ref(&mut self, pick: ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{parse, Command};
    use crate::doc::fake::FakeDoc;
    use crate::draw::LAYER_PATH;
    use crate::geometry::{settle, solve_path, solve_path_from};
    use crate::mailbox::Mailbox;
    use crate::store;
    use crate::template::{
        exit_length, template_center, template_clicks, template_labels, vehicle_length, Side,
        Template,
    };
    use crate::units::decimal;
    use codec::entities::{LwPolyline, LwVertex};
    use codec::types::Vector2;
    use codec::{EntityType, Handle};
    use steerline_engine::free::{FreeSteer, Steering};
    use steerline_engine::kinematics::UnitPose;
    use steerline_engine::path::{end_pose, Click, Pose};

    fn trajectory(id: &str, clicks: &[(f64, f64)]) -> Trajectory {
        Trajectory {
            id: id.into(),
            version: store::FORMAT_VERSION,
            vehicle: steerline_engine::library::builtin().remove(0),
            meters_per_unit: 1.0,
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            clicks: clicks.iter().map(|&(x, y)| Click { x, y }).collect(),
            steering: Vec::new(),
            nodes: Vec::new(),
            frame_every: 5.0,
            entities: Vec::new(),
            stamp: None,
            template: None,
            simulation: None,
            simulation_options: steerline_engine::simulation::SimulationOptions::default(),
            profile: None,
            initial_units: Vec::new(),
            trails: Vec::new(),
            model_3d: false,
            uncoupled_at: None,
            clearance: None,
        }
    }

    #[test]
    fn model_toggle_recovers_old_catalogue_height_and_draws_scaled_undoable_meshes() {
        let mut doc = FakeDoc::with_insunits(4);
        let mut old = trajectory("old", &[(20.0, 0.0)]);
        old.vehicle.units[0].height = None;
        old.meters_per_unit = 0.001;
        let old = redraw(&mut doc, &old).unwrap();
        let drawn = apply(&mut doc, Change::ToggleModel(old.clone()))
            .unwrap()
            .unwrap();
        assert!(drawn.model_3d);
        assert_eq!(store::load(&doc, &old.id).unwrap(), drawn);
        let mut max: f64 = 0.0;
        let mut meshes_found = 0;
        for e in doc.doc.entities() {
            if let EntityType::PolyfaceMesh(mesh) = e {
                assert_eq!(mesh.common.layer, draw::LAYER_MODEL);
                assert_eq!(store::id_of(e).as_deref(), Some(old.id.as_str()));
                max = mesh
                    .vertices
                    .iter()
                    .map(|p| p.location.z)
                    .fold(max, f64::max);
                meshes_found += 1;
            }
        }
        assert!(meshes_found >= 8);
        assert!((max - 3350.0).abs() < 1e-8);
        let reopened = FakeDoc {
            doc: doc.saved(),
            ..FakeDoc::default()
        };
        let record = store::load(&reopened, &old.id).unwrap();
        assert!(record.model_3d);
        let mut saved_meshes = 0;
        for e in reopened.doc.entities() {
            if let EntityType::PolyfaceMesh(mesh) = e {
                assert_eq!(store::id_of(e).as_deref(), Some(record.id.as_str()));
                assert!(record.entities.contains(&mesh.common.handle.value()));
                saved_meshes += 1;
            }
        }
        assert_eq!(saved_meshes, meshes_found);
        one_more_steerline_step(&doc, 0);
        let plain = apply(&mut doc, Change::ToggleModel(drawn))
            .unwrap()
            .unwrap();
        assert!(!plain.model_3d);
        assert!(doc
            .doc
            .entities()
            .all(|e| e.common().layer != draw::LAYER_MODEL));
        one_more_steerline_step(&doc, 1);
    }

    #[test]
    fn redraw_replaces_the_stored_entities_and_keeps_the_id() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = redraw(&mut doc, &trajectory("T7", &[(20.0, 0.0)])).unwrap();
        assert!(!first.entities.is_empty());
        assert_eq!(store::load(&doc, "T7").unwrap(), first);

        let mut longer = first.clone();
        longer.clicks.push(Click { x: 40.0, y: 4.0 });
        let second = redraw(&mut doc, &longer).unwrap();
        for h in &first.entities {
            assert!(doc.doc.get_entity(Handle::new(*h)).is_none());
        }
        assert_eq!(doc.doc.entities().count(), second.entities.len());
        assert_eq!(store::load(&doc, "T7").unwrap(), second);
        assert_eq!(doc.record_count(), 1);
    }

    /// Un vehículo guardado que no es válido se explica con los nombres en
    /// castellano al leer las trayectorias del dibujo (lo que hacen EDIT,
    /// CONTINUE, VEHICLE y DELETE), no con los campos internos.
    #[test]
    fn an_invalid_stored_vehicle_is_named_in_spanish() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = redraw(&mut doc, &trajectory("T8", &[(20.0, 0.0)])).unwrap();
        t.vehicle.units[0].rear_overhang = -1.5;
        store::save(&mut doc, &t).unwrap();
        let catalog = Catalog::load(&mut doc);
        assert!(catalog.trajectories.is_empty());
        let error = doc.errors.last().expect("avisa que no se puede leer");
        assert!(error.contains("voladizo trasero"), "{error}");
        assert!(error.contains("-1,5"), "{error}");
        assert!(!error.contains("unit 1"), "{error}");
    }

    /// `doc` tiene exactamente las entidades de `t` y su registro dice `t`.
    fn only(doc: &FakeDoc, t: &Trajectory) {
        assert_eq!(doc.doc.entities().count(), t.entities.len());
        for h in &t.entities {
            assert!(doc.doc.get_entity(Handle::new(*h)).is_some(), "falta {h:x}");
        }
        assert_eq!(&store::load(doc, &t.id).unwrap(), t);
        assert_eq!(doc.record_count(), 1);
    }

    #[test]
    fn a_failed_save_of_a_new_trajectory_leaves_nothing() {
        let mut doc = FakeDoc::with_insunits(6);
        doc.refuse_records = true;
        assert!(redraw(&mut doc, &trajectory("T1", &[(20.0, 0.0)])).is_err());
        assert_eq!(doc.doc.entities().count(), 0, "entidades huérfanas");
        assert_eq!(doc.record_count(), 0);
    }

    #[test]
    fn a_failed_save_while_continuing_keeps_the_old_drawing() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = redraw(&mut doc, &trajectory("T1", &[(20.0, 0.0)])).unwrap();
        let mut longer = first.clone();
        longer.clicks.push(Click { x: 40.0, y: 4.0 });
        doc.refuse_records = true;
        assert!(redraw(&mut doc, &longer).is_err());
        only(&doc, &first);
    }

    #[test]
    fn refused_entities_draw_nothing_and_keep_the_old_drawing() {
        let mut doc = FakeDoc::with_insunits(6);
        doc.accept_only = Some(3);
        let err = redraw(&mut doc, &trajectory("T1", &[(20.0, 0.0)])).unwrap_err();
        assert!(err.contains("entidades"), "{err}");
        assert_eq!(doc.doc.entities().count(), 0, "entidades huérfanas");
        assert_eq!(doc.record_count(), 0);

        doc.accept_only = None;
        let first = redraw(&mut doc, &trajectory("T1", &[(20.0, 0.0)])).unwrap();
        let mut longer = first.clone();
        longer.clicks.push(Click { x: 40.0, y: 4.0 });
        doc.accept_only = Some(3);
        assert!(redraw(&mut doc, &longer).is_err());
        only(&doc, &first);
    }

    #[test]
    fn an_invalid_stored_vehicle_is_an_error_and_writes_nothing() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory("T3", &[(20.0, 0.0)]);
        t.vehicle.units[0].width = -1.0;
        let err = redraw(&mut doc, &t).unwrap_err();
        assert!(err.contains("T3"), "{err}");
        assert_eq!(doc.doc.entities().count(), 0);
        assert_eq!(doc.record_count(), 0);
    }

    #[test]
    fn redraw_never_deletes_an_entity_of_another_trajectory() {
        let mut doc = FakeDoc::with_insunits(6);
        let other = redraw(&mut doc, &trajectory("T1", &[(20.0, 0.0)])).unwrap();
        let mut t = trajectory("T2", &[(20.0, 5.0)]);
        // Un registro que nombra por error entidades de T1.
        t.entities = other.entities.clone();
        redraw(&mut doc, &t).unwrap();
        for h in &other.entities {
            assert!(doc.doc.get_entity(Handle::new(*h)).is_some());
        }
    }

    fn pt(x: f64, y: f64) -> [f64; 3] {
        [x, y, 0.0]
    }

    /// Escribe lo que dejó en el buzón el comando que devolvió `step`, como
    /// hace el complemento al recibir `STLN FINISH <n>`.
    fn finish(
        step: CommandStep,
        mailbox: &Mailbox<Change>,
        doc: &mut FakeDoc,
    ) -> Result<Option<Trajectory>, String> {
        let CommandStep::Dispatch(script) = step else {
            panic!("se esperaba Dispatch: {step:?}");
        };
        // OCS corre el guion línea por línea; la primera es FINISH.
        let line = script.lines().next().unwrap_or_default();
        let Some(Ok(Command::Finish(generation))) = parse(line) else {
            panic!("«{line}» no es FINISH");
        };
        let change = mailbox
            .claim(generation, 0)
            .expect("el comando dejó su cambio");
        apply(doc, change)
    }

    /// `t` dibujada en `doc` como al terminar de conducir.
    fn drawn(doc: &mut FakeDoc, t: Trajectory) -> Trajectory {
        apply(doc, Change::New(t)).unwrap().unwrap()
    }

    /// Vértices `(x, y, bulge)` del recorrido dibujado de `t`.
    fn path_vertices(doc: &FakeDoc, t: &Trajectory) -> Vec<(f64, f64, f64)> {
        t.entities
            .iter()
            .find_map(|&h| match doc.doc.get_entity(Handle::new(h)) {
                Some(EntityType::LwPolyline(p)) if p.common.layer == LAYER_PATH => Some(
                    p.vertices
                        .iter()
                        .map(|v| (v.location.x, v.location.y, v.bulge))
                        .collect(),
                ),
                _ => None,
            })
            .expect("la trayectoria no tiene recorrido")
    }

    fn same(a: (f64, f64, f64), b: (f64, f64, f64)) -> bool {
        (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9 && (a.2 - b.2).abs() < 1e-9
    }

    fn one_more_steerline_step(doc: &FakeDoc, before: usize) {
        assert_eq!(doc.undo_groups.len(), before + 1, "{:?}", doc.undo_groups);
        assert_eq!(doc.undo_groups.last().map(String::as_str), Some(UNDO_LABEL));
        assert_eq!(doc.open_groups, 0);
    }

    /// Edita la trayectoria `t`: elige el punto más cercano a `near` y lo
    /// lleva a `to`. Devuelve el comando y el paso del último clic.
    fn edit(
        doc: &mut FakeDoc,
        mailbox: &Mailbox<Change>,
        t: &Trajectory,
        near: (f64, f64),
        to: (f64, f64),
    ) -> (EditNodes, CommandStep) {
        let mut e = EditNodes::start(doc, mailbox.open(0)).unwrap();
        assert!(e.needs_object_pick());
        let picked = e.on_object_pick(Handle::new(t.entities[0]), pt(0.0, 0.0));
        assert!(matches!(picked, CommandStep::NeedPoint));
        assert!(!e.needs_object_pick());
        assert!(matches!(
            e.on_point(pt(near.0, near.1)),
            CommandStep::NeedPoint
        ));
        let step = e.on_point(pt(to.0, to.1));
        (e, step)
    }

    /// La trayectoria del vehículo `id` por la polilínea de `vertices`, con
    /// `STLN FOLLOW` desde su comienzo, sin dibujar.
    fn following(doc: &mut FakeDoc, id: &str, vertices: &[(f64, f64)], closed: bool) -> Trajectory {
        let mut p = LwPolyline::new();
        for &(x, y) in vertices {
            p.add_vertex(LwVertex::from_coords(x, y));
        }
        p.is_closed = closed;
        let line = doc.doc.add_entity(EntityType::LwPolyline(p)).unwrap();
        let near = [vertices[0].0, vertices[0].1, 0.0];
        crate::follow::trajectory(doc, line, near, vehicle_named(id)).unwrap()
    }

    /// El largo del recorrido de `t` y la postura con que termina.
    fn driven(t: &Trajectory) -> (f64, Pose) {
        let path = geometry::trajectory_path(t);
        let long = path.segments.iter().map(length).sum();
        (long, end_pose(path.start, &path.segments))
    }

    /// Al llevar hacia adentro un extremo de una línea seguida, la línea se acorta,
    /// también en el registro: el vehículo no va hasta el final viejo y vuelve.
    #[test]
    fn moving_an_end_of_a_followed_line_shortens_it() {
        let bus = "mercedes-benz-o500u";
        let mut doc = FakeDoc::with_insunits(6);
        let line = [(0.0, 0.0), (100.0, 0.0), (200.0, 0.0)];
        let t = following(&mut doc, bus, &line, false);
        let first = drawn(&mut doc, t);
        let mailbox = Mailbox::default();
        let (_, step) = edit(&mut doc, &mailbox, &first, (199.0, 1.0), (180.0, 0.0));
        let shorter = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        let (long, end) = driven(&shorter);
        assert!(
            (long - 180.0).abs() < 1e-6 && end.heading.abs() < 1e-9,
            "{long}"
        );
        assert!(shorter.trails[0].iter().all(|p| p.x < 180.0));
        let (_, step) = edit(&mut doc, &mailbox, &shorter, (1.0, 1.0), (50.0, 0.0));
        let later = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        let (long, end) = driven(&later);
        assert!(
            (long - 130.0).abs() < 1e-6 && end.heading.abs() < 1e-9,
            "{long}"
        );
        assert!(later.trails[0].iter().all(|p| p.x > 50.0));
        assert_eq!(store::load(&doc, &later.id).unwrap(), later);
    }

    /// Al llevar el comienzo a otro tramo de la línea, el vehículo parte con la
    /// dirección de ese tramo, y no con la que tenía.
    #[test]
    fn a_moved_start_of_a_followed_line_takes_its_direction() {
        let mut doc = FakeDoc::with_insunits(6);
        let line = [(0.0, 0.0), (60.0, 0.0), (60.0, 80.0)];
        let t = following(&mut doc, "mercedes-benz-o500u", &line, false);
        let first = drawn(&mut doc, t);
        let mailbox = Mailbox::default();
        let (_, step) = edit(&mut doc, &mailbox, &first, (0.0, 1.0), (60.0, 30.0));
        let later = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        let (long, end) = driven(&later);
        let up = std::f64::consts::FRAC_PI_2;
        assert!((later.start.heading - up).abs() < 1e-6, "{:?}", later.start);
        assert!((long - 50.0).abs() < 1e-6, "{long}");
        assert!((end.heading - up).abs() < 1e-6, "{end:?}");
    }

    /// Si no se alcanza a llegar al final que se mueve, va en rojo solo lo que
    /// falta, y no la línea entera.
    #[test]
    fn the_preview_of_a_moved_end_marks_only_what_is_missing() {
        let mut doc = FakeDoc::with_insunits(6);
        // Un retorno de 3 m de ancho que termina a los 4 m.
        let line = [(0.0, 0.0), (200.0, 0.0), (200.0, 3.0), (196.0, 3.0)];
        let t = following(&mut doc, "mercedes-benz-o500u", &line, false);
        let first = drawn(&mut doc, t);
        let mailbox = Mailbox::default();
        let mut e = EditNodes::start(&mut doc, mailbox.open(0)).unwrap();
        e.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        e.on_point(pt(196.0, 3.0));
        let red = |wires: Vec<PreviewWire>| {
            let long = |w: &[[f64; 3]]| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
            wires
                .iter()
                .filter_map(|w| match w {
                    PreviewWire::Polyline { points, color } if *color == Some(WARNING_COLOR) => {
                        Some(points.windows(2).map(long).sum::<f64>())
                    }
                    _ => None,
                })
                .sum::<f64>()
        };
        let missing = red(e.on_cursor_move(pt(195.0, 3.0)));
        assert!((1.0..40.0).contains(&missing), "{missing:.1} m en rojo");
        assert_eq!(red(e.on_cursor_move(pt(150.0, 0.0))), 0.0);
    }

    /// Un vehículo que no puede seguir la línea no la recorta ni cruza en recto:
    /// `STLN VEHICLE` y `STLN COUPLE` lo dicen, como `STLN FOLLOW`.
    #[test]
    fn a_followed_line_is_redone_whole_or_not_at_all() {
        let mut doc = FakeDoc::with_insunits(6);
        // Un zigzag de 18 m que el automóvil sigue y el camión no.
        let mut line = vec![(0.0, 0.0), (300.0, 0.0)];
        let mut heading = 0.0f64;
        for k in 0..8 {
            heading += f64::to_radians(if k % 2 == 0 { 165.0 } else { -165.0 });
            let last = line[line.len() - 1];
            line.push((last.0 + 18.0 * heading.cos(), last.1 + 18.0 * heading.sin()));
        }
        let last = line[line.len() - 1];
        line.push((last.0 + 300.0, last.1));
        let mut t = following(&mut doc, "nl-crow-automovil", &line, false);
        let truck = vehicle_named("aashto-wb-28d");
        let why = |t: &Trajectory| match redo_with(&truck, t.clone(), false) {
            Err(why) => why,
            Ok(_) => panic!("la rehace"),
        };
        assert_eq!(why(&t), "El vehículo no puede seguir esa línea.");
        // Tampoco si la trayectoria sigue después de la línea.
        t.clicks.push(Click {
            x: last.0 + 330.0,
            y: last.1,
        });
        t.steering.push(Steering::Waypoint { radius: None });
        t.trails.push(Vec::new());
        assert_eq!(why(&t), "El vehículo no puede seguir esa línea.");
        let long = [(0.0, 0.0), (5000.0, 0.0)];
        let long = following(&mut doc, "nl-crow-automovil", &long, false);
        assert_eq!(why(&long), "La línea mide 5,0 km: el máximo es 3 km.");
        let bus = vehicle_named("mercedes-benz-o500u");
        assert!(redo_with(&bus, long, false).is_ok());
    }

    /// En una línea cerrada, el comienzo y el final están en el mismo lugar: se
    /// elige el final detrás de él, por donde llega el vehículo, y el comienzo
    /// delante.
    #[test]
    fn both_ends_of_a_closed_line_can_be_picked() {
        let mut doc = FakeDoc::with_insunits(6);
        let square = [
            (60.0, 0.0),
            (120.0, 0.0),
            (120.0, 120.0),
            (0.0, 120.0),
            (0.0, 0.0),
        ];
        let mut t = following(&mut doc, "aashto-wb-19", &square, true);
        assert_eq!(nearest(&t, Click { x: 58.0, y: 1.0 }), 1);
        assert_eq!(nearest(&t, Click { x: 62.0, y: 1.0 }), 0);
        t.clicks.push(Click { x: 100.0, y: 0.0 });
        t.steering.push(Steering::Waypoint { radius: None });
        t.trails.push(Vec::new());
        assert_eq!(nearest(&t, Click { x: 58.0, y: 1.0 }), 1);
        assert_eq!(nearest(&t, Click { x: 99.0, y: 1.0 }), 2);
        // En una abierta, cuenta solo la distancia.
        let open = trajectory("", &[(20.0, 0.0), (40.0, 4.0)]);
        assert_eq!(nearest(&open, Click { x: -5.0, y: 0.0 }), 0);
    }

    #[test]
    fn moving_a_node_resolves_the_rest_from_their_clicks() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(
            &mut doc,
            trajectory("", &[(20.0, 0.0), (40.0, 4.0), (60.0, 4.0)]),
        );
        let before = path_vertices(&doc, &first);
        let groups = doc.undo_groups.len();
        let mailbox = Mailbox::default();

        let (e, step) = edit(&mut doc, &mailbox, &first, (40.5, 3.0), (40.0, 8.0));
        assert!(e.prompt().contains("punto 2"), "{}", e.prompt());
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();

        let stored = store::load(&doc, &first.id).unwrap();
        assert_eq!(stored, moved);
        assert_eq!(stored.start, first.start);
        assert_eq!(stored.clicks[0], first.clicks[0]);
        assert_eq!(stored.clicks[1], Click { x: 40.0, y: 8.0 });
        assert_eq!(stored.clicks[2], first.clicks[2]);
        // Vértice k: inicio del tramo k + 1 (con su bulge). El tramo 1 sigue
        // igual; desde el tramo 2 la geometría cambia.
        let after = path_vertices(&doc, &stored);
        assert_eq!(after.len(), before.len());
        assert!(same(after[0], before[0]), "{after:?} / {before:?}");
        assert!((after[1].0, after[1].1) == (before[1].0, before[1].1));
        assert!(
            !same(after[1], before[1]),
            "el arco del tramo 2 debía cambiar"
        );
        assert!(
            !same(after[2], before[2]),
            "el final del tramo 2 debía moverse"
        );
        assert!((after[2].0 - 40.0).abs() < 1e-9 && (after[2].1 - 8.0).abs() < 1e-9);
        only(&doc, &stored);
        one_more_steerline_step(&doc, groups);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn redraw_survives_erased_entities() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = redraw(&mut doc, &trajectory("T1", &[(20.0, 0.0), (40.0, 4.0)])).unwrap();
        // Se borra a mano la mitad de las entidades.
        for h in t.entities.iter().step_by(2) {
            assert!(doc.doc.remove_entity(Handle::new(*h)).is_some());
        }
        let again = redraw(&mut doc, &t).unwrap();
        assert_eq!(again.entities.len(), t.entities.len(), "un juego completo");
        only(&doc, &again);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn changing_the_vehicle_redraws_with_its_snapshot() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0), (40.0, 4.0)]));
        let other = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id != first.vehicle.id)
            .unwrap();
        let groups = doc.undo_groups.len();
        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, other.clone(), mailbox.open(0)).unwrap();
        assert!(c.needs_object_pick());
        assert!(c.prompt().contains(&other.id), "{}", c.prompt());
        let step = c.on_object_pick(Handle::new(first.entities[1]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();

        let stored = store::load(&doc, &first.id).unwrap();
        assert_eq!(
            stored.vehicle, other,
            "el registro trae la copia del nuevo vehículo"
        );
        assert_eq!(stored.clicks, first.clicks);
        assert_eq!(stored, changed);
        for h in &first.entities {
            assert!(doc.doc.get_entity(Handle::new(*h)).is_none(), "quedó {h:x}");
        }
        only(&doc, &stored);
        one_more_steerline_step(&doc, groups);
    }

    #[test]
    fn a_redo_writes_the_current_format_version() {
        let mut doc = FakeDoc::with_insunits(6);
        let drawn_now = drawn(&mut doc, trajectory("", &[(20.0, 0.0), (40.0, 4.0)]));
        // Un registro escrito por un Steerline anterior (formato 0).
        let old = Trajectory {
            version: 0,
            ..drawn_now
        };
        store::save(&mut doc, &old).unwrap();
        let other = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id != old.vehicle.id)
            .unwrap();
        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, other, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(old.entities[0]), pt(0.0, 0.0));
        let redone = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(redone.version, store::FORMAT_VERSION);
        assert_eq!(
            store::load(&doc, &old.id).unwrap().version,
            store::FORMAT_VERSION
        );
        // Al mover un punto, igual.
        store::save(
            &mut doc,
            &Trajectory {
                version: 0,
                ..redone.clone()
            },
        )
        .unwrap();
        let before = store::load(&doc, &old.id).unwrap();
        let (_, step) = edit(&mut doc, &mailbox, &before, (40.0, 4.0), (40.0, 6.0));
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(moved.version, store::FORMAT_VERSION);
    }

    #[test]
    fn delete_removes_entities_and_record() {
        let mut doc = FakeDoc::with_insunits(6);
        let kept = drawn(&mut doc, trajectory("", &[(20.0, 0.0)]));
        let gone = drawn(&mut doc, trajectory("", &[(20.0, 6.0)]));
        let groups = doc.undo_groups.len();
        let mailbox = Mailbox::default();
        let mut d = Delete::start(&mut doc, mailbox.open(0)).unwrap();
        assert!(d.needs_object_pick());
        assert!(d.prompt().contains("borrar"), "{}", d.prompt());
        let step = d.on_object_pick(Handle::new(gone.entities[2]), pt(0.0, 0.0));
        assert_eq!(finish(step, &mailbox, &mut doc).unwrap(), None);

        for h in &gone.entities {
            assert!(doc.doc.get_entity(Handle::new(*h)).is_none(), "quedó {h:x}");
        }
        assert!(store::load(&doc, &gone.id).is_err(), "quedó el registro");
        only(&doc, &kept);
        one_more_steerline_step(&doc, groups);
    }

    #[test]
    fn placing_models_switches_to_shaded_with_edges_and_removing_them_does_not() {
        let mut doc = FakeDoc::with_insunits(6);
        let plain = drawn(&mut doc, trajectory("", &[(20.0, 0.0)]));
        let mailbox = Mailbox::default();
        let mut on = ToggleModel::start(&mut doc, mailbox.open(0)).unwrap();
        let step = on.on_object_pick(Handle::new(plain.entities[0]), pt(0.0, 0.0));
        let CommandStep::Dispatch(script) = &step else {
            panic!("se esperaba Dispatch: {step:?}");
        };
        let lines: Vec<&str> = script.lines().collect();
        assert_eq!(lines.len(), 2, "{script}");
        assert_eq!(lines[1], SHADED_STYLE);
        assert_eq!(SHADED_STYLE, "VSCURRENT GOURAUDSHADEDWITHEDGES");
        let with = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert!(with.model_3d);
        let mut off = ToggleModel::start(&mut doc, mailbox.open(0)).unwrap();
        let step = off.on_object_pick(Handle::new(with.entities[0]), pt(0.0, 0.0));
        let CommandStep::Dispatch(script) = &step else {
            panic!("se esperaba Dispatch: {step:?}");
        };
        assert_eq!(script.lines().count(), 1, "{script}");
        let without = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert!(!without.model_3d);
    }

    #[test]
    fn removing_the_last_segment_redraws_without_it() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(
            &mut doc,
            trajectory("", &[(20.0, 0.0), (40.0, 0.0), (60.0, 5.0)]),
        );
        let groups = doc.undo_groups.len();
        let mailbox = Mailbox::default();
        let mut r = RemoveLast::start(&mut doc, mailbox.open(0)).unwrap();
        assert!(r.needs_object_pick());
        assert_eq!(r.prompt(), "Elija la trayectoria:");
        let step = r.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let shorter = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(shorter.id, first.id);
        assert_eq!(shorter.clicks, first.clicks[..2].to_vec());
        only(&doc, &shorter);
        one_more_steerline_step(&doc, groups);
    }

    #[test]
    fn a_single_segment_is_not_removed() {
        let mut doc = FakeDoc::with_insunits(6);
        let only_one = drawn(&mut doc, trajectory("", &[(20.0, 0.0)]));
        let mailbox = Mailbox::default();
        let mut r = RemoveLast::start(&mut doc, mailbox.open(0)).unwrap();
        let step = r.on_object_pick(Handle::new(only_one.entities[0]), pt(0.0, 0.0));
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        assert!(r.prompt().contains("un solo tramo"), "{}", r.prompt());
        assert!(mailbox.is_empty());
        only(&doc, &only_one);
    }

    /// Las rectas rojas del recorrido de `t`, hasta los clics que el vehículo no
    /// alcanza: de dónde a dónde, en unidades del dibujo.
    fn misses(doc: &codec::Document, t: &Trajectory) -> Vec<[(f64, f64); 2]> {
        t.entities
            .iter()
            .filter_map(|&h| match doc.get_entity(Handle::new(h)) {
                Some(EntityType::Line(l)) => {
                    assert_eq!(l.common.layer, LAYER_PATH);
                    assert_eq!(l.common.color, codec::types::Color::Index(1));
                    Some([(l.start.x, l.start.y), (l.end.x, l.end.y)])
                }
                _ => None,
            })
            .collect()
    }

    fn near(a: (f64, f64), b: (f64, f64)) -> bool {
        (a.0 - b.0).hypot(a.1 - b.1) < 1e-6
    }

    /// Un clic que un movimiento deja sin alcanzar no desaparece callado: queda en
    /// su lugar, marcado en rojo desde donde el vehículo sigue de largo, y se puede
    /// mover a donde lo alcance.
    #[test]
    fn a_click_left_unreachable_by_a_move_stays_marked_in_red() {
        let mut doc = FakeDoc::with_insunits(6);
        doc.undoable = true;
        let first = drawn(
            &mut doc,
            trajectory("", &[(20.0, 0.0), (40.0, 0.0), (60.0, 0.0), (70.0, 90.0)]),
        );
        assert!(misses(&doc.doc, &first).is_empty());
        let path = path_vertices(&doc, &first);
        let mailbox = Mailbox::default();
        // Con el punto 2 en (40, 30), el vehículo llega a él mirando a más de
        // 90° del punto 3, y de ahí va directo al 4.
        let (_, step) = edit(&mut doc, &mailbox, &first, (40.0, 0.0), (40.0, 30.0));
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        let mut clicks = first.clicks.clone();
        clicks[1] = Click { x: 40.0, y: 30.0 };
        assert_eq!(moved.clicks, clicks);
        let marks = misses(&doc.doc, &moved);
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert!(near(marks[0][0], (40.0, 30.0)) && near(marks[0][1], (60.0, 0.0)));
        let end = path_vertices(&doc, &moved).pop().unwrap();
        assert!(near((end.0, end.1), (70.0, 90.0)), "{end:?}");
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        only(&doc, &moved);
        // Una silueta al partir y una en cada clic que alcanza: 1, 2 y 4.
        assert_eq!(Geometry::of(&moved).plans.len(), 4);
        // Se guarda, y otro redibujo lo vuelve a marcar.
        for saved in [doc.saved(), doc.saved_dxf()] {
            let mut again = FakeDoc {
                doc: saved,
                ..FakeDoc::default()
            };
            let loaded = store::load(&again, &moved.id).unwrap();
            assert_eq!((&loaded, misses(&again.doc, &loaded).len()), (&moved, 1));
            let redrawn = redraw(&mut again, &loaded).unwrap();
            assert_eq!(misses(&again.doc, &redrawn), marks);
        }

        // El clic perdido se mueve como cualquiera.
        let (e, step) = edit(&mut doc, &mailbox, &moved, (60.0, 0.0), (43.0, 60.0));
        assert!(e.prompt().contains("punto 3"), "{}", e.prompt());
        let fixed = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(fixed.clicks[2], Click { x: 43.0, y: 60.0 });
        assert!(misses(&doc.doc, &fixed).is_empty());
        only(&doc, &fixed);
        // Y con el primero de vuelta en su lugar, el tercero también se alcanza.
        doc.undo();
        let (_, step) = edit(&mut doc, &mailbox, &moved, (40.0, 30.0), (40.0, 0.0));
        let back = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(back.clicks, first.clicks);
        assert!(misses(&doc.doc, &back).is_empty());
        assert_eq!(path_vertices(&doc, &back), path);
    }

    /// Un vehículo que no alcanza un clic lo deja marcado, y otro que sí lo alcanza
    /// vuelve a pasar por él: el recorrido queda como era.
    #[test]
    fn changing_the_vehicle_marks_what_it_misses_and_changing_back_recovers_it() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory("", &[(20.0, 0.0), (27.0, 5.5), (28.0, 40.0)]);
        // El arco hasta el segundo clic, de 7,2 m de radio, lo hace el automóvil y
        // no el tracto.
        t.vehicle = vehicle_named("nl-crow-automovil");
        t.steering = vec![Steering::Geometric { radius: None }; 3];
        let first = drawn(&mut doc, t);
        assert!(misses(&doc.doc, &first).is_empty());
        let path = path_vertices(&doc, &first);
        let mailbox = Mailbox::default();
        let redone = |doc: &mut FakeDoc, t: &Trajectory, id: &str| {
            let mut c = ChangeVehicle::start(doc, vehicle_named(id), mailbox.open(0)).unwrap();
            let step = c.on_object_pick(Handle::new(t.entities[0]), pt(0.0, 0.0));
            finish(step, &mailbox, doc).unwrap().unwrap()
        };
        let truck = redone(&mut doc, &first, "aashto-wb-19");
        assert_eq!(
            (&truck.clicks, &truck.steering),
            (&first.clicks, &first.steering)
        );
        let marks = misses(&doc.doc, &truck);
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert!(near(marks[0][0], (20.0, 0.0)) && near(marks[0][1], (27.0, 5.5)));
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        only(&doc, &truck);
        let back = redone(&mut doc, &truck, "nl-crow-automovil");
        assert!(misses(&doc.doc, &back).is_empty());
        assert_eq!(path_vertices(&doc, &back), path);
        assert_eq!(store::load(&doc, &first.id).unwrap().clicks, first.clicks);
    }

    /// La recta roja de un clic de marcha atrás sale del eje trasero, el que lo
    /// tenía que alcanzar, y va en las unidades del dibujo.
    #[test]
    fn a_missed_reverse_click_is_marked_from_the_rear_axle() {
        use steerline_engine::free::Reverse;
        for (insunits, unit) in [(6, 1.0), (4, 0.001)] {
            let mut doc = FakeDoc::with_insunits(insunits);
            let back = Steering::Reverse(Reverse::Follow { radius: None });
            let mut t = trajectory("", &[(25.0, 0.0), (40.0, 0.0), (5.0, -3.0)]);
            t.steering = vec![Steering::Follow { radius: None }, back, back];
            t.meters_per_unit = unit;
            let drawn = drawn(&mut doc, t);
            let marks = misses(&doc.doc, &drawn);
            let [ends] = marks[..] else {
                panic!("{marks:?}");
            };
            let [from, click] = ends.map(|p| (p.0 * unit, p.1 * unit));
            let rear = (25.0 - drawn.vehicle.wheelbase(), 0.0);
            assert!(near(from, rear), "{from:?}, {rear:?}");
            assert!(near(click, (40.0, 0.0)), "{click:?}");
        }
    }

    /// Un clic al que el vehículo solo se acerca, porque el recto que llegaba a él ahora
    /// pide un giro más cerrado que el mínimo, tampoco se alcanza: se marca desde donde
    /// termina su tramo, con el eje delantero o, en marcha atrás, con el trasero.
    #[test]
    fn a_click_the_vehicle_only_comes_close_to_is_marked_too() {
        use steerline_engine::free::Reverse;
        let mut doc = FakeDoc::with_insunits(6);
        let forward = wb19(&[(20.0, 0.0), (40.0, 0.0), (60.0, 0.0), (90.0, 0.0)]);
        let mut back = wb19(&[(40.0, 0.0), (15.0, 0.0), (0.0, 0.0)]);
        let straight = Steering::Reverse(Reverse::Straight);
        back.steering = vec![Steering::Arc, straight, straight];
        for (t, moved, to, lost) in [
            (forward, (20.0, 0.0), (20.0, 6.0), (60.0, 0.0)),
            (back, (15.0, 0.0), (15.0, 9.0), (0.0, 0.0)),
        ] {
            let first = drawn(&mut doc, t);
            assert!(misses(&doc.doc, &first).is_empty());
            let mailbox = Mailbox::default();
            let (e, step) = edit(&mut doc, &mailbox, &first, moved, to);
            assert!(matches!(step, CommandStep::Dispatch(_)), "{}", e.prompt());
            let after = finish(step, &mailbox, &mut doc).unwrap().unwrap();
            let marks = misses(&doc.doc, &after);
            let [[from, click]] = marks[..] else {
                panic!("{lost:?}: {marks:?}");
            };
            assert!(near(click, lost), "{click:?}");
            assert!((from.0 - click.0).hypot(from.1 - click.1) > 1.0, "{from:?}");
            // El recorrido dibujado pasa por ahí.
            let of = after.entities.iter();
            let path = of.filter_map(|&h| match doc.doc.get_entity(Handle::new(h)) {
                Some(EntityType::LwPolyline(p)) if p.common.layer == LAYER_PATH => Some(p),
                _ => None,
            });
            let mut vertices = path.flat_map(|p| &p.vertices);
            assert!(vertices.any(|v| near((v.location.x, v.location.y), from)));
            // De vuelta en su lugar, todos se alcanzan.
            let (_, step) = edit(&mut doc, &mailbox, &after, to, moved);
            let back = finish(step, &mailbox, &mut doc).unwrap().unwrap();
            assert!(misses(&doc.doc, &back).is_empty());
        }
        // Una línea que se acaba en un retorno termina donde quedó el vehículo.
        let turn = [(0.0, 0.0), (60.0, 0.0), (60.0, 6.0), (54.0, 6.0)];
        let t = following(&mut doc, "aashto-wb-28d", &turn, false);
        let line = drawn(&mut doc, t);
        let end = path_vertices(&doc, &line).pop().unwrap();
        assert!((end.0 - 54.0).hypot(end.1 - 6.0) > 1.0, "{end:?}");
        assert!(misses(&doc.doc, &line).is_empty());
    }

    /// La vista previa de `EDIT` marca los clics que el movimiento deja sin
    /// alcanzar, antes de aceptarlo.
    #[test]
    fn the_edit_preview_marks_the_clicks_that_the_move_leaves_out() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(
            &mut doc,
            trajectory("", &[(20.0, 0.0), (40.0, 0.0), (60.0, 0.0)]),
        );
        let mailbox = Mailbox::default();
        let mut e = EditNodes::start(&mut doc, mailbox.open(0)).unwrap();
        e.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        e.on_point(pt(40.0, 0.0));
        let red = |wires: Vec<PreviewWire>| {
            let lines = wires.into_iter().filter_map(|w| match w {
                PreviewWire::Polyline { points, color } if color == Some(WARNING_COLOR) => {
                    Some((points[0], points[points.len() - 1]))
                }
                _ => None,
            });
            lines.collect::<Vec<_>>()
        };
        assert!(red(e.on_cursor_move(pt(41.0, 1.0))).is_empty());
        let marks = red(e.on_cursor_move(pt(40.0, 30.0)));
        let at = |p: [f64; 3]| (p[0], p[1]);
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert!(near(at(marks[0].0), (40.0, 30.0)) && near(at(marks[0].1), (60.0, 0.0)));
    }

    /// Una trayectoria con un clic perdido se simula, se continúa y se acorta como
    /// las demás. `REMOVE` quita el último clic, alcanzado o no, y no deja una
    /// trayectoria sin ningún tramo; `UNCOUPLE` no toma un clic que no se alcanza.
    #[test]
    fn a_path_with_a_missed_click_works_like_any_other() {
        let mut doc = FakeDoc::with_insunits(6);
        let lost = drawn(
            &mut doc,
            wb19(&[(20.0, 0.0), (10.0, 0.0), (60.0, 2.0), (50.0, 2.0)]),
        );
        assert_eq!(misses(&doc.doc, &lost).len(), 2);
        let simulated = apply(
            &mut doc,
            Change::Simulate {
                before: lost.clone(),
                settings: FreeSteer::default(),
                options: SimulationOptions::default(),
            },
        )
        .unwrap()
        .unwrap();
        assert!(simulated.simulation.is_some());
        assert_eq!(misses(&doc.doc, &simulated).len(), 2);

        let mailbox = Mailbox::default();
        let mut c = Uncouple::start(&mut doc, mailbox.open(0)).unwrap();
        c.on_object_pick(Handle::new(simulated.entities[0]), pt(0.0, 0.0));
        assert!(matches!(c.on_point(pt(10.0, 0.0)), CommandStep::NeedPoint));
        assert_eq!(
            c.prompt(),
            "Ese punto ya no se alcanza. Elija el punto donde desenganchar:"
        );
        let step = c.on_point(pt(60.0, 2.0));
        let uncoupled = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(uncoupled.uncoupled_at, Some(3));

        let removed = |doc: &mut FakeDoc, t: &Trajectory| {
            let mut r = RemoveLast::start(doc, mailbox.open(0)).unwrap();
            let step = r.on_object_pick(Handle::new(t.entities[0]), pt(0.0, 0.0));
            match step {
                CommandStep::NeedPoint => Err(r.prompt()),
                step => Ok(finish(step, &mailbox, doc).unwrap().unwrap()),
            }
        };
        let three = removed(&mut doc, &uncoupled).unwrap();
        assert_eq!((three.clicks.len(), misses(&doc.doc, &three).len()), (3, 1));
        let two = removed(&mut doc, &three).unwrap();
        assert_eq!((two.clicks.len(), misses(&doc.doc, &two).len()), (2, 1));
        let one = removed(&mut doc, &two).unwrap();
        assert_eq!((one.clicks.len(), misses(&doc.doc, &one).len()), (1, 0));
        // Con el primer clic perdido, quitar el segundo no dejaría nada.
        let start = drawn(&mut doc, wb19(&[(-10.0, 0.0), (20.0, 0.0)]));
        let why = removed(&mut doc, &start).unwrap_err();
        assert!(why.contains("un solo tramo"), "{why}");
    }

    /// Una trayectoria desenganchada en un clic que el vehículo nuevo no alcanza va
    /// enganchada entera, el lado seguro, con ese clic marcado; al volver a
    /// alcanzarlo, se desengancha ahí otra vez.
    #[test]
    fn a_missed_uncoupling_click_keeps_the_trailer_until_it_is_reached_again() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(
            &mut doc,
            Trajectory {
                uncoupled_at: Some(2),
                ..wb19(&[(20.0, 0.0), (40.0, 0.0), (80.0, 60.0)])
            },
        );
        let units = |t: &Trajectory| Geometry::of(t).frames.last().unwrap().units.len();
        assert_eq!(units(&first), 1);
        let mailbox = Mailbox::default();
        let (_, step) = edit(&mut doc, &mailbox, &first, (20.0, 0.0), (45.0, 0.0));
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!((misses(&doc.doc, &moved).len(), units(&moved)), (1, 2));
        let (_, step) = edit(&mut doc, &mailbox, &moved, (45.0, 0.0), (20.0, 0.0));
        let back = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!((back.uncoupled_at, units(&back)), (Some(2), 1));
    }

    #[test]
    fn a_move_out_of_reach_keeps_asking() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0), (40.0, 0.0)]));
        let mailbox = Mailbox::default();
        // El punto 2 detrás de donde termina el tramo 1.
        let (mut e, step) = edit(&mut doc, &mailbox, &first, (40.0, 0.0), (10.0, 0.0));
        assert!(matches!(step, CommandStep::NeedPoint));
        assert!(e.prompt().contains("detrás"), "{}", e.prompt());
        assert!(mailbox.is_empty());
        // Sigue pidiendo la posición del mismo punto.
        let step = e.on_point(pt(45.0, 2.0));
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(
            moved.clicks,
            vec![first.clicks[0], Click { x: 45.0, y: 2.0 }]
        );
    }

    #[test]
    fn a_move_that_makes_a_segment_too_long_keeps_asking() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0), (40.0, 0.0)]));
        let mailbox = Mailbox::default();
        let (mut e, step) = edit(&mut doc, &mailbox, &first, (40.0, 0.0), (3_000.0, 0.0));
        assert!(matches!(step, CommandStep::NeedPoint));
        assert!(e.prompt().contains("2 km"), "{}", e.prompt());
        assert!(!e.prompt().contains("  "), "{:?}", e.prompt());
        assert!(mailbox.is_empty());
        let step = e.on_point(pt(45.0, 0.0));
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(moved.clicks[1], Click { x: 45.0, y: 0.0 });
    }

    #[test]
    fn a_stored_segment_too_long_is_not_simulated() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = trajectory("T1", &[(20.0, 0.0), (100_000.0, 0.0)]);
        let err = redraw(&mut doc, &t).unwrap_err();
        assert!(err.contains("2 km") && err.contains("T1"), "{err}");
        assert!(!err.contains("  "), "{err:?}");
        assert_eq!(doc.doc.entities().count(), 0);
        assert_eq!(doc.record_count(), 0);
    }

    #[test]
    fn moving_the_start_keeps_its_direction() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0), (40.0, 4.0)]));
        let mailbox = Mailbox::default();
        let (e, step) = edit(&mut doc, &mailbox, &first, (0.3, 0.2), (0.0, 2.0));
        assert!(e.prompt().contains("inicial"), "{}", e.prompt());
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(
            moved.start,
            Pose {
                x: 0.0,
                y: 2.0,
                heading: 0.0
            }
        );
        assert_eq!(moved.clicks, first.clicks);
    }

    #[test]
    fn picking_something_else_keeps_asking() {
        let mut doc = FakeDoc::with_insunits(6);
        drawn(&mut doc, trajectory("", &[(20.0, 0.0)]));
        let mut plain = LwPolyline::new();
        plain.vertices = vec![
            LwVertex::new(Vector2::new(0.0, 5.0)),
            LwVertex::new(Vector2::new(5.0, 5.0)),
        ];
        let other = doc.add_entities(vec![EntityType::LwPolyline(plain)])[0];
        let mailbox = Mailbox::default();
        let vehicle = steerline_engine::library::builtin().remove(1);
        let commands: Vec<Box<dyn InteractiveCommand>> = vec![
            Box::new(EditNodes::start(&mut doc, mailbox.open(0)).unwrap()),
            Box::new(ChangeVehicle::start(&mut doc, vehicle, mailbox.open(0)).unwrap()),
            Box::new(Delete::start(&mut doc, mailbox.open(0)).unwrap()),
            Box::new(RemoveLast::start(&mut doc, mailbox.open(0)).unwrap()),
            Box::new(PlaceStamp::start(&mut doc, mailbox.open(0)).unwrap()),
            Box::new(Uncouple::start(&mut doc, mailbox.open(0)).unwrap()),
            Box::new(
                Couple::start(
                    &mut doc,
                    steerline_engine::library::builtin(),
                    Vec::new(),
                    mailbox.open(0),
                )
                .unwrap(),
            ),
        ];
        for mut c in commands {
            assert!(matches!(
                c.on_object_pick(other, pt(1.0, 5.0)),
                CommandStep::NeedPoint
            ));
            assert!(c.needs_object_pick());
            assert!(c.prompt().contains("Steerline"), "{}", c.prompt());
            assert!(matches!(c.on_enter(), CommandStep::Cancel));
        }
        assert!(mailbox.is_empty());
    }

    #[test]
    fn a_pasted_copy_never_edits_or_deletes_the_original() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0)]));
        let copy = doc.paste(first.entities[0]);
        let mailbox = Mailbox::default();
        let vehicle = steerline_engine::library::builtin().remove(1);
        let commands: Vec<Box<dyn InteractiveCommand>> = vec![
            Box::new(EditNodes::start(&mut doc, mailbox.open(0)).unwrap()),
            Box::new(ChangeVehicle::start(&mut doc, vehicle, mailbox.open(0)).unwrap()),
            Box::new(Delete::start(&mut doc, mailbox.open(0)).unwrap()),
            Box::new(RemoveLast::start(&mut doc, mailbox.open(0)).unwrap()),
            Box::new(PlaceStamp::start(&mut doc, mailbox.open(0)).unwrap()),
            Box::new(Uncouple::start(&mut doc, mailbox.open(0)).unwrap()),
            Box::new(
                Couple::start(
                    &mut doc,
                    steerline_engine::library::builtin(),
                    Vec::new(),
                    mailbox.open(0),
                )
                .unwrap(),
            ),
        ];
        for mut c in commands {
            assert!(matches!(
                c.on_object_pick(copy, pt(1.0, 0.0)),
                CommandStep::NeedPoint
            ));
            assert!(c.needs_object_pick(), "sigue pidiendo una entidad");
            let prompt = c.prompt();
            assert!(
                prompt.contains("copia") && prompt.contains(&first.id),
                "{prompt}"
            );
        }
        assert!(mailbox.is_empty());
        assert_eq!(store::load(&doc, &first.id).unwrap(), first);
    }

    #[test]
    fn without_trajectories_the_commands_do_not_start() {
        let mut doc = FakeDoc::with_insunits(6);
        let mailbox = Mailbox::default();
        let vehicle = steerline_engine::library::builtin().remove(0);
        assert!(EditNodes::start(&mut doc, mailbox.open(0)).is_err());
        assert!(ChangeVehicle::start(&mut doc, vehicle, mailbox.open(0)).is_err());
        assert!(Delete::start(&mut doc, mailbox.open(0)).is_err());
        assert!(RemoveLast::start(&mut doc, mailbox.open(0)).is_err());
        assert!(Uncouple::start(&mut doc, mailbox.open(0)).is_err());
        assert!(Couple::start(
            &mut doc,
            steerline_engine::library::builtin(),
            Vec::new(),
            mailbox.open(0)
        )
        .is_err());
    }

    #[test]
    fn a_trajectory_changed_after_the_pick_is_left_alone() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0)]));
        let mailbox = Mailbox::default();
        let mut d = Delete::start(&mut doc, mailbox.open(0)).unwrap();
        let step = d.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        // Entretanto la trayectoria se rehízo (otro intervalo de cuadros).
        let changed = redraw(
            &mut doc,
            &Trajectory {
                frame_every: 2.0,
                ..first.clone()
            },
        )
        .unwrap();
        let groups = doc.undo_groups.len();
        let err = finish(step, &mailbox, &mut doc).unwrap_err();
        assert!(err.contains(&first.id), "{err}");
        only(&doc, &changed);
        assert_eq!(
            doc.undo_groups.len(),
            groups,
            "no se abrió un paso de deshacer"
        );
    }

    #[test]
    fn a_trajectory_changed_after_the_pick_is_not_shortened() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0), (40.0, 0.0)]));
        let mailbox = Mailbox::default();
        let mut r = RemoveLast::start(&mut doc, mailbox.open(0)).unwrap();
        let step = r.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let changed = redraw(
            &mut doc,
            &Trajectory {
                frame_every: 2.0,
                ..first.clone()
            },
        )
        .unwrap();
        let err = finish(step, &mailbox, &mut doc).unwrap_err();
        assert!(err.contains(&first.id), "{err}");
        only(&doc, &changed);
    }

    /// OCS recorre el dibujo entero cada vez que quita algo: en un plano grande, quitar
    /// una por una las entidades de una trayectoria larga lo deja congelado.
    #[test]
    fn the_old_drawing_of_a_path_is_removed_in_one_go() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0), (40.0, 4.0)]));
        assert!(first.entities.len() > 10, "{}", first.entities.len());
        doc.removals = 0;
        let second = redraw(&mut doc, &first).unwrap();
        only(&doc, &second);
        assert_eq!(doc.removals, 1);
        apply(&mut doc, Change::Delete(second)).unwrap();
        assert_eq!(doc.removals, 2);
    }

    #[test]
    fn a_refused_removal_is_reported() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0)]));
        doc.refuse_removals = true;
        let mut longer = first.clone();
        longer.clicks.push(Click { x: 40.0, y: 4.0 });
        let second = redraw(&mut doc, &longer).unwrap();
        assert_eq!(store::load(&doc, &first.id).unwrap(), second);
        assert!(
            doc.errors
                .iter()
                .any(|e| e.contains("no quitó") && e.contains(&first.id)),
            "{:?}",
            doc.errors
        );

        let err = apply(&mut doc, Change::Delete(second.clone())).unwrap_err();
        assert!(err.contains("no quitó"), "{err}");
        assert_eq!(
            store::load(&doc, &first.id).unwrap(),
            second,
            "el registro sigue"
        );
        assert_eq!(doc.open_groups, 0);
    }

    #[test]
    fn the_edit_preview_marks_the_nearest_point_then_follows_the_cursor() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0), (40.0, 4.0)]));
        let mailbox = Mailbox::default();
        let mut e = EditNodes::start(&mut doc, mailbox.open(0)).unwrap();
        assert!(
            e.on_cursor_move(pt(20.0, 1.0)).is_empty(),
            "nada antes de elegir"
        );
        e.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));

        // Una marca por punto (el inicial y los dos clics); en rojo, la del
        // más cercano al cursor.
        let marks = e.on_cursor_move(pt(19.0, 1.0));
        assert_eq!(marks.len(), 3);
        let red: Vec<_> = marks
            .iter()
            .filter(|w| w.color() == Some(WARNING_COLOR))
            .collect();
        assert_eq!(red.len(), 1);
        assert!(matches!(red[0], PreviewWire::Circle { center, .. } if center[0] == 20.0));

        // Al mover el punto 2, el vehículo llega al cursor.
        e.on_point(pt(40.0, 4.0));
        let front = first.vehicle.units[0].front_overhang;
        let wires = e.on_cursor_move(pt(50.0, 0.0));
        let tips: Vec<f64> = wires
            .iter()
            .filter_map(|w| match w {
                PreviewWire::Polyline { points, .. } => {
                    points.iter().map(|p| p[0]).reduce(f64::max)
                }
                _ => None,
            })
            .collect();
        assert!(
            tips.iter().any(|x| *x > 50.0 && *x < 50.0 + front + 1.0),
            "{tips:?}"
        );
        // Detrás del vehículo: una línea roja hacia el cursor.
        let wires = e.on_cursor_move(pt(10.0, 0.0));
        assert!(wires.iter().any(|w| w.color() == Some(WARNING_COLOR)));
        assert_eq!(doc.undo_groups.len(), 1, "la vista previa no escribe");
    }

    /// Una trayectoria de clics libres, cada uno con su volante.
    fn free_trajectory(id: &str, steps: &[((f64, f64), FreeSteer)]) -> Trajectory {
        let mut t = trajectory(id, &[]);
        t.set_steps(
            steps
                .iter()
                .map(|&((x, y), free)| (Click { x, y }, Steering::Free(free)))
                .collect(),
        );
        t
    }

    fn vehicle_named(id: &str) -> Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == id)
            .unwrap()
    }

    /// Radios de los arcos del recorrido de `t`.
    fn arc_radii(t: &Trajectory) -> Vec<f64> {
        solve_path(&t.vehicle, t.start, &t.steps())
            .segments
            .iter()
            .filter_map(|s| match s {
                steerline_engine::path::Segment::Arc { radius, .. } => Some(*radius),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn moving_a_free_node_keeps_its_steering() {
        let mut doc = FakeDoc::with_insunits(6);
        let slow = FreeSteer {
            speed_kmh: 4.0,
            ..FreeSteer::default()
        };
        let wide = FreeSteer {
            radius: Some(40.0),
            ..FreeSteer::default()
        };
        let first = drawn(
            &mut doc,
            free_trajectory("", &[((30.0, 8.0), slow), ((70.0, 8.0), wide)]),
        );
        let mailbox = Mailbox::default();
        let (e, step) = edit(&mut doc, &mailbox, &first, (70.0, 8.0), (70.0, 14.0));
        assert!(e.prompt().contains("punto 2"), "{}", e.prompt());
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();

        let stored = store::load(&doc, &first.id).unwrap();
        assert_eq!(stored, moved);
        assert_eq!(
            stored.steering,
            vec![Steering::Free(slow), Steering::Free(wide)]
        );
        assert_eq!(stored.clicks[1], Click { x: 70.0, y: 14.0 });
        let path = solve_path(&stored.vehicle, stored.start, &stored.steps());
        let end = end_pose(path.start, &path.segments);
        assert!((end.x - 70.0).hypot(end.y - 14.0) < 1e-3, "{end:?}");
        only(&doc, &stored);
    }

    #[test]
    fn remove_last_drops_the_last_steering_too() {
        let mut doc = FakeDoc::with_insunits(6);
        let slow = FreeSteer {
            speed_kmh: 4.0,
            ..FreeSteer::default()
        };
        let first = drawn(
            &mut doc,
            free_trajectory(
                "",
                &[
                    ((30.0, 8.0), slow),
                    ((70.0, 8.0), FreeSteer::default()),
                    ((110.0, 8.0), FreeSteer::default()),
                ],
            ),
        );
        let mailbox = Mailbox::default();
        let mut r = RemoveLast::start(&mut doc, mailbox.open(0)).unwrap();
        let step = r.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let shorter = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(shorter.clicks.len(), 2);
        assert_eq!(shorter.steering.len(), shorter.clicks.len());
        assert_eq!(shorter.steering, first.steering[..2].to_vec());
        only(&doc, &shorter);
    }

    #[test]
    fn a_smaller_vehicle_follows_its_own_minimum() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = free_trajectory("", &[((1.0, 30.0), FreeSteer::default())]);
        t.vehicle = vehicle_named("aashto-wb-19");
        let first = drawn(&mut doc, t);
        let car = vehicle_named("redevu-auto-579");
        let (big, small) = (
            first.vehicle.min_front_axle_radius(),
            car.min_front_axle_radius(),
        );
        assert!(small < big - 1.0, "{small} / {big}");
        assert!((arc_radii(&first)[0] - big).abs() < 1e-9);

        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, car, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(changed.steering, first.steering);
        let radii = arc_radii(&changed);
        assert_eq!(radii.len(), 1);
        assert!((radii[0] - small).abs() < 1e-9, "{radii:?} / {small}");
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn a_radius_grown_by_speed_is_not_reported_as_a_raised_radius() {
        let mut doc = FakeDoc::with_insunits(6);
        let fast = FreeSteer {
            speed_kmh: 50.0,
            ..FreeSteer::default()
        };
        let mut t = free_trajectory("", &[((0.0, 300.0), fast)]);
        t.vehicle = vehicle_named("redevu-auto-579");
        let first = drawn(&mut doc, t);
        let truck = vehicle_named("aashto-wb-19");
        assert!(fast.speed_radius() > truck.min_front_axle_radius());

        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, truck, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        // El radio sigue siendo el de la velocidad y no hay aviso de radio subido.
        assert!((arc_radii(&changed)[0] - fast.speed_radius()).abs() < 1e-9);
        assert!(
            doc.errors
                .iter()
                .all(|e| !e.contains("menor que el radio mínimo del vehículo nuevo")),
            "{:?}",
            doc.errors
        );
    }

    #[test]
    fn a_typical_libre_click_at_speed_keeps_its_curve_when_the_vehicle_changes() {
        let mut doc = FakeDoc::with_insunits(6);
        let fast = FreeSteer {
            speed_kmh: 50.0,
            ..FreeSteer::default()
        };
        // Un clic común: la curva llega a él con un radio mayor que el de la
        // velocidad (no es el recurso de giro y recto).
        let mut t = free_trajectory("", &[((150.0, 60.0), fast)]);
        t.vehicle = vehicle_named("redevu-auto-579");
        let first = drawn(&mut doc, t);
        let truck = vehicle_named("aashto-wb-19");
        let before = arc_radii(&first);
        assert!(before[0] > fast.speed_radius() * 1.5, "{before:?}");

        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, truck, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        let radii = arc_radii(&changed);
        assert!(!radii.is_empty());
        for r in &radii {
            assert!(*r >= fast.speed_radius() - 1e-9, "{r}");
        }
        let end = steerline_engine::path::end_pose(
            changed.start,
            &solve_path(&changed.vehicle, changed.start, &changed.steps()).segments,
        );
        assert!((end.x - 150.0).hypot(end.y - 60.0) < 1e-3, "{end:?}");
        assert!(
            doc.errors
                .iter()
                .all(|e| !e.contains("menor que el radio mínimo del vehículo nuevo")),
            "{:?}",
            doc.errors
        );
    }

    #[test]
    fn a_set_radius_under_the_new_minimum_is_raised() {
        let mut doc = FakeDoc::with_insunits(6);
        let tight = FreeSteer {
            radius: Some(8.0),
            ..FreeSteer::default()
        };
        let mut t = free_trajectory("", &[((1.0, 30.0), tight)]);
        t.vehicle = vehicle_named("redevu-auto-579");
        let first = drawn(&mut doc, t);
        let truck = vehicle_named("aashto-wb-19");
        let min = truck.min_front_axle_radius();
        assert!(min > 8.0, "{min}");
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);

        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, truck, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        // El radio guardado no cambia; al resolver se toma el mínimo.
        assert_eq!(changed.steering, first.steering);
        assert!((arc_radii(&changed)[0] - min).abs() < 1e-9);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn a_fixed_arc_radius_under_the_new_minimum_is_raised() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = free_trajectory("", &[((1.0, 30.0), FreeSteer::default())]);
        t.vehicle = vehicle_named("redevu-auto-579");
        t.set_steps(vec![(
            Click { x: 30.0, y: 30.0 },
            Steering::FixedArc { radius: Some(10.0) },
        )]);
        let first = drawn(&mut doc, t);
        let truck = vehicle_named("aashto-wb-19");
        let min = truck.min_front_axle_radius();
        assert!(min > 10.0, "{min}");
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);

        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, truck, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(changed.steering, first.steering);
        assert!((arc_radii(&changed)[0] - min).abs() < 1e-9);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn a_geometric_node_moved_inside_the_turning_circle_is_refused_in_plain_words() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory("", &[]);
        t.set_steps(
            [(30.0, 0.0), (70.0, 8.0)]
                .into_iter()
                .map(|(x, y)| (Click { x, y }, Steering::Geometric { radius: None }))
                .collect(),
        );
        let first = drawn(&mut doc, t);
        let mailbox = Mailbox::default();
        let (e, step) = edit(&mut doc, &mailbox, &first, (30.0, 0.0), (4.0, 3.0));
        assert!(matches!(step, CommandStep::NeedPoint));
        let prompt = e.prompt();
        assert!(
            prompt.contains("Ese punto queda dentro del círculo de giro."),
            "{prompt}"
        );
    }

    #[test]
    fn a_free_node_moved_inside_the_turning_circle_is_refused_in_plain_words() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(
            &mut doc,
            free_trajectory(
                "",
                &[
                    ((30.0, 8.0), FreeSteer::default()),
                    ((70.0, 8.0), FreeSteer::default()),
                ],
            ),
        );
        let mailbox = Mailbox::default();
        let (e, step) = edit(&mut doc, &mailbox, &first, (30.0, 8.0), (1.0, 3.0));
        assert!(matches!(step, CommandStep::NeedPoint));
        let prompt = e.prompt();
        assert!(prompt.contains("Ese punto ya no se alcanza."), "{prompt}");
    }

    /// Entities of `doc` on the stamp layer that carry the id `id`, and the
    /// text of those that are text.
    fn stamp_parts(doc: &FakeDoc, id: &str) -> (usize, Vec<String>) {
        let mut count = 0;
        let mut texts = Vec::new();
        for e in doc.doc.entities() {
            if e.common().layer == draw::LAYER_STAMP && store::id_of(e).as_deref() == Some(id) {
                count += 1;
                if let EntityType::Text(t) = e {
                    texts.push(t.value.clone());
                }
            }
        }
        (count, texts)
    }

    /// Lower-left corner of the stamp drawn for `id`: the smallest x and y of
    /// its polylines, wheels (their bottom) and texts (their insertion
    /// point), in drawing units.
    fn stamp_corner(doc: &FakeDoc, id: &str) -> (f64, f64) {
        let mut corner = (f64::MAX, f64::MAX);
        let mut take = |x: f64, y: f64| {
            corner.0 = corner.0.min(x);
            corner.1 = corner.1.min(y);
        };
        for e in doc.doc.entities() {
            if e.common().layer != draw::LAYER_STAMP || store::id_of(e).as_deref() != Some(id) {
                continue;
            }
            match e {
                EntityType::LwPolyline(p) => {
                    for v in &p.vertices {
                        take(v.location.x, v.location.y);
                    }
                }
                EntityType::Circle(c) => take(c.center.x - c.radius, c.center.y - c.radius),
                EntityType::Text(t) => take(t.insertion_point.x, t.insertion_point.y),
                _ => {}
            }
        }
        corner
    }

    /// `corner` (the lowest-left point of the whole stamp) lies where a stamp
    /// placed at `at` has it: the picked point is the lower-left corner of the
    /// whole stamp, so nothing goes left of or below it and the lowest text
    /// sits less than one text height (0,5 m) above it. `scale` is drawing
    /// units per metre.
    fn at_corner(corner: (f64, f64), at: (f64, f64), scale: f64) -> bool {
        (corner.0 - at.0).abs() < 1e-6 * scale
            && corner.1 >= at.1 - 1e-9
            && corner.1 <= at.1 + 0.5 * scale
    }

    /// Runs `STLN SHEET` on `t`: picks an entity, then the point `at`.
    fn place_stamp(
        doc: &mut FakeDoc,
        mailbox: &Mailbox<Change>,
        t: &Trajectory,
        at: (f64, f64),
    ) -> Trajectory {
        let mut c = PlaceStamp::start(doc, mailbox.open(0)).unwrap();
        assert!(c.needs_object_pick());
        assert_eq!(c.prompt(), "Elija la trayectoria:");
        let picked = c.on_object_pick(Handle::new(t.entities[0]), pt(0.0, 0.0));
        assert!(matches!(picked, CommandStep::NeedPoint));
        assert!(!c.needs_object_pick());
        assert_eq!(c.prompt(), "Punto de la ficha:");
        let step = c.on_point(pt(at.0, at.1));
        finish(step, mailbox, doc).unwrap().unwrap()
    }

    #[test]
    fn stamp_command_places_the_stamp_and_redraws() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0), (40.0, 4.0)]));
        assert_eq!(stamp_parts(&doc, &first.id).0, 0);
        let groups = doc.undo_groups.len();
        let mailbox = Mailbox::default();

        let placed = place_stamp(&mut doc, &mailbox, &first, (10.0, -20.0));

        assert_eq!(placed.stamp, Some(Click { x: 10.0, y: -20.0 }));
        let stored = store::load(&doc, &first.id).unwrap();
        assert_eq!(stored, placed);
        let (count, texts) = stamp_parts(&doc, &first.id);
        assert!(count > 0 && !texts.is_empty());
        assert!(
            texts
                .iter()
                .any(|t| t.contains(&format!("Nombre: {}", first.vehicle.name))),
            "{texts:?}"
        );
        let corner = stamp_corner(&doc, &first.id);
        assert!(at_corner(corner, (10.0, -20.0), 1.0), "{corner:?}");
        only(&doc, &placed);
        one_more_steerline_step(&doc, groups);
    }

    #[test]
    fn a_second_stamp_moves_it() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0)]));
        let mailbox = Mailbox::default();
        let one = place_stamp(&mut doc, &mailbox, &first, (10.0, -20.0));
        let (count, _) = stamp_parts(&doc, &first.id);
        let before = stamp_corner(&doc, &first.id);

        let two = place_stamp(&mut doc, &mailbox, &one, (50.0, -30.0));

        assert_eq!(two.stamp, Some(Click { x: 50.0, y: -30.0 }));
        let (again, _) = stamp_parts(&doc, &first.id);
        assert_eq!(again, count, "one stamp, not two");
        let after = stamp_corner(&doc, &first.id);
        assert!(
            (after.0 - before.0 - 40.0).abs() < 1e-9,
            "{before:?} {after:?}"
        );
        assert!(
            (after.1 - before.1 + 10.0).abs() < 1e-9,
            "{before:?} {after:?}"
        );
        only(&doc, &two);
    }

    #[test]
    fn changing_the_vehicle_redraws_the_stamp_in_place() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0), (40.0, 4.0)]));
        let mailbox = Mailbox::default();
        let placed = place_stamp(&mut doc, &mailbox, &first, (10.0, -20.0));
        let other = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id != placed.vehicle.id)
            .unwrap();

        let mut c = ChangeVehicle::start(&mut doc, other.clone(), mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(placed.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();

        assert_eq!(changed.stamp, Some(Click { x: 10.0, y: -20.0 }));
        let (_, texts) = stamp_parts(&doc, &first.id);
        assert!(
            texts
                .iter()
                .any(|t| t.contains(&format!("Nombre: {}", other.name))),
            "{texts:?}"
        );
        assert!(
            texts.iter().all(|t| !t.contains(&placed.vehicle.name)),
            "{texts:?}"
        );
        let corner = stamp_corner(&doc, &first.id);
        assert!(at_corner(corner, (10.0, -20.0), 1.0), "{corner:?}");
        only(&doc, &changed);
    }

    #[test]
    fn deleting_the_trajectory_deletes_the_stamp_and_undo_restores_both() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0)]));
        let mailbox = Mailbox::default();
        let placed = place_stamp(&mut doc, &mailbox, &first, (10.0, -20.0));
        assert!(stamp_parts(&doc, &first.id).0 > 0);
        let all = doc.doc.entities().count();
        assert_eq!(all, placed.entities.len());

        let mut d = Delete::start(&mut doc, mailbox.open(0)).unwrap();
        // Picking one of the stamp's own entities finds the trajectory too.
        let stamp_handle = placed
            .entities
            .iter()
            .copied()
            .find(|&h| match doc.doc.get_entity(Handle::new(h)) {
                Some(e) => e.common().layer == draw::LAYER_STAMP,
                None => false,
            })
            .expect("the stamp has entities");
        let step = d.on_object_pick(Handle::new(stamp_handle), pt(0.0, 0.0));
        let groups = doc.undo_groups.len();
        assert_eq!(finish(step, &mailbox, &mut doc).unwrap(), None);

        assert_eq!(doc.doc.entities().count(), 0, "nothing left");
        assert_eq!(stamp_parts(&doc, &first.id).0, 0);
        assert!(store::load(&doc, &first.id).is_err());
        // One undo step covers the stamp and the trajectory together.
        one_more_steerline_step(&doc, groups);
    }

    #[test]
    fn a_stamp_in_a_millimetre_drawing_is_stored_in_metres() {
        let mut doc = FakeDoc::with_insunits(4);
        let mut t = trajectory("", &[(20.0, 0.0), (40.0, 4.0)]);
        t.meters_per_unit = 0.001;
        t.clicks = vec![Click { x: 20.0, y: 0.0 }, Click { x: 40.0, y: 4.0 }];
        let first = drawn(&mut doc, t);
        let mailbox = Mailbox::default();

        let placed = place_stamp(&mut doc, &mailbox, &first, (10_000.0, -20_000.0));

        let at = placed.stamp.unwrap();
        assert!(
            (at.x - 10.0).abs() < 1e-9 && (at.y + 20.0).abs() < 1e-9,
            "{at:?}"
        );
        let corner = stamp_corner(&doc, &first.id);
        assert!(
            at_corner(corner, (10_000.0, -20_000.0), 1000.0),
            "{corner:?}"
        );
        assert_eq!(store::load(&doc, &first.id).unwrap().stamp, Some(at));
    }

    #[test]
    fn the_stamp_takes_the_last_free_click_and_a_pasted_copy_is_refused() {
        let mut doc = FakeDoc::with_insunits(6);
        let slow = FreeSteer {
            speed_kmh: 4.0,
            ..FreeSteer::default()
        };
        let fast = FreeSteer {
            speed_kmh: 12.0,
            ..FreeSteer::default()
        };
        let first = drawn(
            &mut doc,
            free_trajectory("", &[((30.0, 8.0), slow), ((70.0, 8.0), fast)]),
        );
        let copy = doc.paste(first.entities[0]);
        let mailbox = Mailbox::default();
        let mut c = PlaceStamp::start(&mut doc, mailbox.open(0)).unwrap();
        assert!(matches!(
            c.on_object_pick(copy, pt(0.0, 0.0)),
            CommandStep::NeedPoint
        ));
        assert!(c.needs_object_pick());
        assert!(c.prompt().contains("copia"), "{}", c.prompt());
        assert!(mailbox.is_empty());

        place_stamp(&mut doc, &mailbox, &first, (0.0, -20.0));
        let (_, texts) = stamp_parts(&doc, &first.id);
        assert!(
            texts.contains(&"Velocidad: 12 km/h".to_string()),
            "{texts:?}"
        );
        assert!(
            texts.iter().all(|t| !t.starts_with("Velocidad: 4")),
            "{texts:?}"
        );
    }

    #[test]
    fn placing_the_stamp_again_at_the_same_point_says_so() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0)]));
        let mailbox = Mailbox::default();
        let one = place_stamp(&mut doc, &mailbox, &first, (10.0, -20.0));
        let (count, _) = stamp_parts(&doc, &first.id);

        let two = place_stamp(&mut doc, &mailbox, &one, (10.0, -20.0));

        assert_eq!(two.stamp, one.stamp);
        assert_eq!(stamp_parts(&doc, &first.id).0, count);
        only(&doc, &two);
    }

    #[test]
    fn moving_a_node_keeps_the_stamp() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(
            &mut doc,
            trajectory("", &[(20.0, 0.0), (40.0, 4.0), (60.0, 4.0)]),
        );
        let mailbox = Mailbox::default();
        let placed = place_stamp(&mut doc, &mailbox, &first, (10.0, -20.0));
        let (count, _) = stamp_parts(&doc, &first.id);

        let (_, step) = edit(&mut doc, &mailbox, &placed, (40.0, 4.0), (40.0, 6.0));
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();

        assert_ne!(moved.clicks, placed.clicks);
        assert_eq!(moved.stamp, Some(Click { x: 10.0, y: -20.0 }));
        assert_eq!(store::load(&doc, &first.id).unwrap().stamp, moved.stamp);
        assert_eq!(stamp_parts(&doc, &first.id).0, count);
        let corner = stamp_corner(&doc, &first.id);
        assert!(at_corner(corner, (10.0, -20.0), 1.0), "{corner:?}");
        only(&doc, &moved);
    }

    #[test]
    fn removing_the_last_segment_keeps_the_stamp() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(
            &mut doc,
            trajectory("", &[(20.0, 0.0), (40.0, 0.0), (60.0, 5.0)]),
        );
        let mailbox = Mailbox::default();
        let placed = place_stamp(&mut doc, &mailbox, &first, (10.0, -20.0));
        let (count, _) = stamp_parts(&doc, &first.id);

        let mut r = RemoveLast::start(&mut doc, mailbox.open(0)).unwrap();
        let step = r.on_object_pick(Handle::new(placed.entities[0]), pt(0.0, 0.0));
        let shorter = finish(step, &mailbox, &mut doc).unwrap().unwrap();

        assert_eq!(shorter.clicks, placed.clicks[..2].to_vec());
        assert_eq!(shorter.stamp, Some(Click { x: 10.0, y: -20.0 }));
        assert_eq!(store::load(&doc, &first.id).unwrap().stamp, shorter.stamp);
        assert_eq!(stamp_parts(&doc, &first.id).0, count);
        let corner = stamp_corner(&doc, &first.id);
        assert!(at_corner(corner, (10.0, -20.0), 1.0), "{corner:?}");
        only(&doc, &shorter);
    }

    /// A trajectory of `vehicle` made from `template`, drawn in `doc`.
    fn drawn_template(doc: &mut FakeDoc, vehicle: Vehicle, template: Template) -> Trajectory {
        let mut t = trajectory("", &[]);
        t.vehicle = vehicle;
        t.set_steps(
            template_clicks(&t.vehicle, t.start, &template)
                .into_iter()
                .map(|c| (c, Steering::Arc))
                .collect(),
        );
        t.template = Some(template);
        drawn(doc, t)
    }

    fn a_template() -> Template {
        Template {
            angle_deg: 90,
            side: Side::Right,
            radius: None,
            ..Template::default()
        }
    }

    /// How many template-layer entities `doc` holds for `id`, and the texts
    /// among them.
    fn template_parts(doc: &FakeDoc, id: &str) -> (usize, Vec<String>) {
        let mut count = 0;
        let mut texts = Vec::new();
        for e in doc.doc.entities() {
            if e.common().layer != crate::draw::LAYER_TEMPLATE
                || store::id_of(e).as_deref() != Some(id)
            {
                continue;
            }
            count += 1;
            if let EntityType::Text(t) = e {
                texts.push(t.value.clone());
            }
        }
        (count, texts)
    }

    fn longer_vehicle(than: &Vehicle) -> Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .filter(|v| vehicle_length(v) > vehicle_length(than))
            .max_by(|a, b| {
                a.min_front_axle_radius()
                    .total_cmp(&b.min_front_axle_radius())
            })
            .expect("a longer vehicle")
    }

    #[test]
    fn redraw_adds_the_labels_of_a_template() {
        let mut doc = FakeDoc::with_insunits(6);
        let vehicle = steerline_engine::library::builtin().remove(0);
        let first = drawn_template(&mut doc, vehicle, a_template());
        let (count, texts) = template_parts(&doc, &first.id);
        // Cross (2) + 3 radius lines + 3 texts.
        assert_eq!(count, 8);
        assert_eq!(texts.len(), 3);
        assert!(texts[0].starts_with("R rueda ext. "), "{texts:?}");
        assert!(texts[1].starts_with("R carrocería ext. "), "{texts:?}");
        assert!(texts[2].starts_with("R interior "), "{texts:?}");
        assert_eq!(first.template, Some(a_template()));
        assert_eq!(store::load(&doc, &first.id).unwrap(), first);
        only(&doc, &first);
        // A common trajectory has none.
        let plain = drawn(&mut doc, trajectory("", &[(20.0, 0.0)]));
        assert_eq!(template_parts(&doc, &plain.id).0, 0);
    }

    #[test]
    fn the_stamp_on_a_template_keeps_the_template_and_its_labels() {
        let mut doc = FakeDoc::with_insunits(6);
        let vehicle = steerline_engine::library::builtin().remove(0);
        let first = drawn_template(&mut doc, vehicle, a_template());
        let (labels, mut texts) = template_parts(&doc, &first.id);
        texts.sort();
        let mailbox = Mailbox::default();

        let placed = place_stamp(&mut doc, &mailbox, &first, (10.0, -40.0));

        assert_eq!(placed.template, Some(a_template()));
        assert_eq!(placed.clicks, first.clicks);
        assert!(placed.stamp.is_some());
        assert_eq!(store::load(&doc, &first.id).unwrap(), placed);
        // The same labels (entity order is not part of the contract).
        let (again, mut after) = template_parts(&doc, &first.id);
        after.sort();
        assert_eq!((again, after), (labels, texts));
        assert!(stamp_parts(&doc, &first.id).0 > 0);
        only(&doc, &placed);
    }

    #[test]
    fn an_uncoupled_template_labels_the_turn_the_tractor_drives() {
        let mut doc = FakeDoc::with_insunits(6);
        let (full, base) = (vehicle_named("aashto-wb-19"), a_template());
        let mut t = trajectory("", &[]);
        t.vehicle = full.clone();
        t.set_steps(
            template_clicks(&full, t.start, &base)
                .into_iter()
                .map(|c| (c, Steering::Arc))
                .collect(),
        );
        t.template = Some(base);
        t.uncoupled_at = Some(0);
        let uncoupled = drawn(&mut doc, t);
        let fixed = Template {
            entry: Some(entry_length(&full, &base)),
            exit: Some(exit_length(&full, &base)),
            ..base
        };
        let alone = drawn_template(&mut doc, full.without_trailers().unwrap(), fixed);
        let texts = |id: &str| {
            let mut v = template_parts(&doc, id).1;
            v.sort();
            v
        };
        assert!(!texts(&uncoupled.id).is_empty());
        assert_eq!(texts(&uncoupled.id), texts(&alone.id));
    }

    #[test]
    fn changing_the_vehicle_rebuilds_the_template() {
        let mut doc = FakeDoc::with_insunits(6);
        let vehicle = steerline_engine::library::builtin().remove(0);
        let first = drawn_template(&mut doc, vehicle, a_template());
        let (_, before) = template_parts(&doc, &first.id);
        let other = longer_vehicle(&first.vehicle);
        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, other.clone(), mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();

        assert_eq!(changed.template, Some(a_template()));
        let expected = template_clicks(&other, changed.start, &a_template());
        assert_eq!(changed.clicks, expected);
        assert!(changed.steps().iter().all(|(_, s)| *s == Steering::Arc));
        // The entry straight is one length of the new vehicle (start at the
        // origin, heading east); the exit is twice as long.
        let length = vehicle_length(&other);
        assert!(
            (changed.clicks[0].x - length).abs() < 1e-6,
            "{:?}",
            changed.clicks
        );
        let last = changed.clicks.last().unwrap();
        let prev = changed.clicks[changed.clicks.len() - 2];
        assert!(((last.x - prev.x).hypot(last.y - prev.y) - 2.0 * length).abs() < 1e-6);
        // The labels are the new vehicle's.
        let geometry = Geometry::of(&changed);
        let want: Vec<String> = template_labels(
            &other,
            &a_template(),
            template_center(&other, changed.start, &a_template()),
            &geometry.sweep,
            &geometry.frames,
            &changed.id,
            1.0,
        )
        .into_iter()
        .filter_map(|e| match e {
            EntityType::Text(t) => Some(t.value),
            _ => None,
        })
        .collect();
        let (count, texts) = template_parts(&doc, &first.id);
        assert_eq!(count, 8);
        let sorted = |mut v: Vec<String>| {
            v.sort();
            v
        };
        assert_eq!(sorted(texts.clone()), sorted(want));
        assert_ne!(sorted(texts), sorted(before));
        only(&doc, &changed);
    }

    fn a_corner() -> Template {
        Template {
            angle_deg: 60,
            side: Side::Left,
            radius: None,
            entry: Some(9.0),
            exit: Some(4.5),
            labels: true,
            corner: true,
        }
    }

    #[test]
    fn changing_the_vehicle_keeps_the_corner_lengths_and_its_labels() {
        let mut doc = FakeDoc::with_insunits(6);
        let vehicle = steerline_engine::library::builtin().remove(0);
        let first = drawn_template(&mut doc, vehicle, a_corner());
        let (_, before) = template_parts(&doc, &first.id);
        assert!(before.iter().any(|t| t == "Entrada 9,00 m"), "{before:?}");
        let other = longer_vehicle(&first.vehicle);
        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, other.clone(), mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(changed.template, Some(a_corner()));
        assert_eq!(
            changed.clicks,
            template_clicks(&other, changed.start, &a_corner())
        );
        // The entry is still 9 m on the new vehicle, whatever its length.
        assert!(
            (changed.clicks[0].x - 9.0).abs() < 1e-6,
            "{:?}",
            changed.clicks
        );
        let (_, after) = template_parts(&doc, &first.id);
        for want in ["Giro de 60°", "Entrada 9,00 m", "Salida 4,50 m"] {
            assert!(after.iter().any(|t| t == want), "{want}: {after:?}");
        }
        let min = decimal(other.min_front_axle_radius());
        assert!(
            after.contains(&format!("R eje delantero {min} m")),
            "{after:?}"
        );
    }

    #[test]
    fn editing_a_corner_makes_it_a_plain_trajectory_like_a_template() {
        let mut doc = FakeDoc::with_insunits(6);
        let vehicle = steerline_engine::library::builtin().remove(0);
        let first = drawn_template(&mut doc, vehicle, a_corner());
        let mailbox = Mailbox::default();
        let mut c = RemoveLast::start(&mut doc, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(changed.template, None);
        assert_eq!(template_parts(&doc, &first.id).0, 0);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn a_set_radius_under_the_new_minimum_is_raised_with_the_notice() {
        let mut doc = FakeDoc::with_insunits(6);
        let vehicle = steerline_engine::library::builtin().remove(0);
        let other = longer_vehicle(&vehicle);
        let (old_min, new_min) = (
            vehicle.min_front_axle_radius(),
            other.min_front_axle_radius(),
        );
        assert!(new_min > old_min);
        let radius = (old_min + new_min) / 2.0;
        let template = Template {
            radius: Some(radius),
            ..a_template()
        };
        let first = drawn_template(&mut doc, vehicle, template);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, other.clone(), mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();

        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        assert_eq!(changed.template, Some(template));
        assert_eq!(
            changed.clicks,
            template_clicks(&other, changed.start, &template)
        );

        // A radius that still reaches the new minimum says nothing.
        let mut quiet = FakeDoc::with_insunits(6);
        let ok = Template {
            radius: Some(new_min + 1.0),
            ..a_template()
        };
        let small = steerline_engine::library::builtin().remove(0);
        let again = drawn_template(&mut quiet, small, ok);
        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut quiet, other, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(again.entities[0]), pt(0.0, 0.0));
        finish(step, &mailbox, &mut quiet).unwrap().unwrap();
        assert!(quiet.errors.is_empty(), "{:?}", quiet.errors);
    }

    #[test]
    fn a_radius_under_the_new_minimum_by_what_two_decimals_hide_says_nothing() {
        let mut doc = FakeDoc::with_insunits(6);
        let vehicle = steerline_engine::library::builtin().remove(0);
        let other = longer_vehicle(&vehicle);
        let new_min = other.min_front_axle_radius();
        let radius = new_min - 1e-4;
        // Both print alike: «X m es menor que … X m» would say nothing.
        assert_eq!(decimal(radius), decimal(new_min));
        let template = Template {
            radius: Some(radius),
            ..a_template()
        };
        let first = drawn_template(&mut doc, vehicle, template);
        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, other.clone(), mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        // The radius is still raised to the minimum.
        assert_eq!(
            changed.clicks,
            template_clicks(&other, changed.start, &a_template())
        );
    }

    #[test]
    fn moving_a_node_turns_a_template_into_a_common_trajectory() {
        let mut doc = FakeDoc::with_insunits(6);
        let vehicle = steerline_engine::library::builtin().remove(0);
        let first = drawn_template(&mut doc, vehicle, a_template());
        assert!(template_parts(&doc, &first.id).0 > 0);
        let mailbox = Mailbox::default();
        let near = first.clicks[0];
        let (_, step) = edit(
            &mut doc,
            &mailbox,
            &first,
            (near.x, near.y),
            (near.x + 1.0, near.y),
        );
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();

        assert_eq!(moved.template, None);
        assert_eq!(store::load(&doc, &first.id).unwrap().template, None);
        assert_eq!(template_parts(&doc, &first.id).0, 0);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        only(&doc, &moved);
    }

    #[test]
    fn removing_the_last_segment_also_drops_the_template() {
        let mut doc = FakeDoc::with_insunits(6);
        let vehicle = steerline_engine::library::builtin().remove(0);
        let first = drawn_template(&mut doc, vehicle, a_template());
        let mailbox = Mailbox::default();
        let mut r = RemoveLast::start(&mut doc, mailbox.open(0)).unwrap();
        let step = r.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let shorter = finish(step, &mailbox, &mut doc).unwrap().unwrap();

        assert_eq!(
            shorter.clicks,
            first.clicks[..first.clicks.len() - 1].to_vec()
        );
        assert_eq!(shorter.template, None);
        assert_eq!(store::load(&doc, &first.id).unwrap().template, None);
        assert_eq!(template_parts(&doc, &first.id).0, 0);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        only(&doc, &shorter);
    }

    /// Red wires of the edit preview with the first click of `t` dragged to `to`.
    fn red_wires_dragging_the_first_click(t: Trajectory, to: (f64, f64)) -> Vec<Vec<[f64; 3]>> {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, t);
        let mailbox = Mailbox::default();
        let mut e = EditNodes::start(&mut doc, mailbox.open(0)).unwrap();
        e.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let near = first.clicks[0];
        e.on_point(pt(near.x, near.y));
        e.on_cursor_move(pt(to.0, to.1))
            .into_iter()
            .filter_map(|w| match w {
                PreviewWire::Polyline { points, color } if color == Some(WARNING_COLOR) => {
                    Some(points)
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_edit_preview_marks_a_free_node_with_the_free_solver() {
        let to = (1.0, 3.0);
        let refused = vec![[0.0, 0.0, 0.0], [to.0, to.1, 0.0]];
        // Libre: el punto queda dentro del giro y se rechaza; una línea roja.
        let free = free_trajectory(
            "",
            &[
                ((30.0, 8.0), FreeSteer::default()),
                ((70.0, 8.0), FreeSteer::default()),
            ],
        );
        let red = red_wires_dragging_the_first_click(free, to);
        assert_eq!(red, vec![refused.clone()], "{} red wires", red.len());
        // Arco: el mismo punto pide un arco más cerrado que el mínimo; el arco
        // limitado, en rojo, como hasta ahora, y la recta hasta el segundo clic,
        // que queda detrás del vehículo.
        let arc = trajectory("", &[(30.0, 8.0), (70.0, 8.0)]);
        let red = red_wires_dragging_the_first_click(arc, to);
        let [lost, arc] = red.as_slice() else {
            panic!("{} red wires", red.len());
        };
        assert_eq!((lost.len(), lost[1]), (2, [70.0, 8.0, 0.0]));
        assert!(arc.len() > 2, "{} points", arc.len());
        assert_eq!(arc[arc.len() - 1], lost[0]);
    }

    // --- Simular ---

    use codec::types::Color;

    const COROLLA: &str = "ficha-automovil-toyota-corolla-hatch-2023";

    /// Un estacionamiento en Libre con el Corolla (el de las pruebas del
    /// motor): un giro a la derecha hasta (5; −2,5) y doce correcciones,
    /// alternando izquierda y derecha, cada una desde donde terminó la
    /// anterior: (grados respecto del rumbo, distancia).
    fn parking() -> Trajectory {
        use steerline_engine::path::solve_tangent;
        const CORRECTIONS: [(f64, f64); 12] = [
            (25.0, 4.0),
            (20.0, 5.0),
            (30.0, 5.0),
            (10.0, 3.0),
            (25.0, 4.0),
            (5.0, 2.0),
            (20.0, 4.0),
            (2.0, 8.0),
            (30.0, 6.0),
            (10.0, 5.0),
            (25.0, 5.0),
            (5.0, 3.0),
        ];
        let mut t = trajectory("", &[]);
        t.vehicle = vehicle_named(COROLLA);
        let min = t.vehicle.min_front_axle_radius();
        let mut clicks = vec![Click { x: 5.0, y: -2.5 }];
        let mut at = t.start;
        let mut corrections = CORRECTIONS.iter().enumerate();
        loop {
            let click = *clicks.last().unwrap();
            let Solved::Segments(s) = solve_tangent(at, click, min) else {
                panic!("{click:?}");
            };
            at = end_pose(at, &s);
            let Some((i, &(deg, dist))) = corrections.next() else {
                break;
            };
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let a = at.heading + side * deg.to_radians();
            clicks.push(Click {
                x: at.x + dist * a.cos(),
                y: at.y + dist * a.sin(),
            });
        }
        t.set_steps(
            clicks
                .into_iter()
                .map(|c| (c, Steering::Geometric { radius: None }))
                .collect(),
        );
        t
    }

    /// Simula con `settings` la trayectoria `t` tal como está guardada.
    fn simulated(doc: &mut FakeDoc, t: &Trajectory, settings: FreeSteer) -> Trajectory {
        simulated_with(doc, t, settings, SimulationOptions::default())
    }

    /// Como `simulated`, con `options`.
    fn simulated_with(
        doc: &mut FakeDoc,
        t: &Trajectory,
        settings: FreeSteer,
        options: SimulationOptions,
    ) -> Trajectory {
        let before = store::load(doc, &t.id).unwrap();
        apply(
            doc,
            Change::Simulate {
                before,
                settings,
                options,
            },
        )
        .unwrap()
        .unwrap()
    }

    /// Las polilíneas del dibujo en `STEERLINE-SIMULACION`.
    fn simulation_layer(doc: &FakeDoc) -> Vec<&LwPolyline> {
        doc.doc
            .entities()
            .filter_map(|e| match e {
                EntityType::LwPolyline(p) if p.common.layer == draw::LAYER_SIMULATION => Some(p),
                _ => None,
            })
            .collect()
    }

    /// Una polilínea dibujada: sus vértices `(x, y, bulge)`, su color y si es
    /// cerrada.
    type Shape = (Vec<(f64, f64, f64)>, Color, bool);

    /// Las polilíneas de `t` en `layer`.
    fn drawing_on(doc: &FakeDoc, t: &Trajectory, layer: &str) -> Vec<Shape> {
        t.entities
            .iter()
            .filter_map(|&h| match doc.doc.get_entity(Handle::new(h)) {
                Some(EntityType::LwPolyline(p)) if p.common.layer == layer => Some((
                    p.vertices
                        .iter()
                        .map(|v| (v.location.x, v.location.y, v.bulge))
                        .collect(),
                    p.common.color,
                    p.is_closed,
                )),
                _ => None,
            })
            .collect()
    }

    const DRAWING_LAYERS: [&str; 4] = [
        draw::LAYER_PATH,
        draw::LAYER_BODY,
        draw::LAYER_WHEELS,
        draw::LAYER_VEHICLE,
    ];

    #[test]
    fn a_simulated_trajectory_places_its_3d_meshes_at_simulated_frames() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(30.0, 0.0), (41.0, 12.0)]));
        let settings = FreeSteer::default();
        let before = simulated(&mut doc, &first, settings);
        let simulation = Simulation::of(&before, &settings).unwrap();
        let model = VehicleModel::new(&before.vehicle).unwrap();
        let mut expected = Vec::new();
        for stretch in &simulation.stretches {
            for plan in &stretch.plans {
                expected.extend(
                    model
                        .at_halves(&plan.units, &plan.halves)
                        .map(|m| m.vertices[0]),
                );
            }
        }
        let after = apply(&mut doc, Change::ToggleModel(before))
            .unwrap()
            .unwrap();
        assert_eq!(after.simulation, Some(settings));
        let found: Vec<_> = doc
            .doc
            .entities()
            .filter_map(|e| match e {
                EntityType::PolyfaceMesh(mesh) => {
                    let p = mesh.vertices[0].location;
                    Some([p.x, p.y, p.z])
                }
                _ => None,
            })
            .collect();
        assert_eq!(found.len(), expected.len());
        for p in expected {
            assert!(found.contains(&p), "falta la malla en {p:?}");
        }
    }

    #[test]
    fn simulating_draws_the_simulation_over_an_unchanged_drawing_in_one_undo_step() {
        let mut doc = FakeDoc::with_insunits(6);
        // Un dibujo antiguo: dos clics Libre con velocidad (30 km/h) y uno
        // geométrico.
        let old = FreeSteer {
            speed_kmh: 30.0,
            ..FreeSteer::default()
        };
        let mut t = trajectory("", &[]);
        t.set_steps(vec![
            (Click { x: 30.0, y: 0.0 }, Steering::Free(old)),
            (Click { x: 60.0, y: 10.0 }, Steering::Free(old)),
            (
                Click { x: 90.0, y: 30.0 },
                Steering::Geometric { radius: None },
            ),
        ]);
        let first = drawn(&mut doc, t);
        assert!(simulation_layer(&doc).is_empty());
        let before: Vec<_> = DRAWING_LAYERS
            .iter()
            .map(|l| drawing_on(&doc, &first, l))
            .collect();
        let groups = doc.undo_groups.len();

        let settings = FreeSteer::default();
        let r = simulated(&mut doc, &first, settings);
        one_more_steerline_step(&doc, groups);
        let stored = store::load(&doc, &first.id).unwrap();
        assert_eq!(stored, r);
        assert_eq!(stored.simulation, Some(settings));
        assert_eq!(stored.steps(), first.steps(), "los clics no cambian");
        only(&doc, &r);
        // Lo dibujado no cambia; la simulación va aparte, con el id.
        let after: Vec<_> = DRAWING_LAYERS
            .iter()
            .map(|l| drawing_on(&doc, &r, l))
            .collect();
        assert_eq!(after, before);
        let layer = simulation_layer(&doc);
        assert!(!layer.is_empty());
        for p in &layer {
            assert_eq!(
                store::id_of(&EntityType::LwPolyline((*p).clone())),
                Some(r.id.clone())
            );
        }
        // La huella, las ruedas y una silueta por clic (y la del inicio).
        let closed = layer.iter().filter(|p| p.is_closed).count();
        assert!(closed >= 4, "{closed}");
    }

    #[test]
    fn the_parking_manoeuvre_at_5_kmh_reports_its_missed_clicks_and_marks_them_red() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, parking());
        simulated(&mut doc, &first, FreeSteer::default());
        // Lo que fija el motor para este caso: no alcanza 8 de 13 clics
        // (índices 1 a 6, 10 y 11) y 11 tramos limitados.
        let red_lines: Vec<_> = simulation_layer(&doc)
            .into_iter()
            .filter(|p| !p.is_closed && p.common.color == Color::Index(1))
            .collect();
        // Una línea por clic no alcanzado (dos vértices, hasta el clic) y
        // cada tramo limitado.
        let to_clicks: Vec<_> = red_lines
            .iter()
            .filter(|p| p.vertices.len() == 2)
            .filter(|p| {
                let end = p.vertices[1].location;
                first.clicks.iter().any(|c| c.x == end.x && c.y == end.y)
            })
            .collect();
        assert_eq!(to_clicks.len(), 8);
        assert_eq!(
            red_lines.len(),
            8 + 11,
            "una por clic y una por tramo limitado"
        );
    }

    #[test]
    fn slow_fast_steering_reaches_every_click() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, parking());
        let settings = FreeSteer {
            speed_kmh: 1.0,
            lock_to_lock_s: 0.5,
            ..FreeSteer::default()
        };
        simulated(&mut doc, &first, settings);
        assert!(simulation_layer(&doc)
            .iter()
            .all(|p| p.common.color != Color::Index(1)));
    }

    #[test]
    fn simulating_with_options_stores_them_and_a_wider_margin_misses_fewer_clicks() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut parking = trajectory("", &[]);
        let geometric = Steering::Geometric { radius: None };
        parking.set_steps(
            [
                (5.0, -2.5),
                (8.53, -4.39),
                (13.13, -6.35),
                (17.99, -7.49),
                (20.97, -7.13),
                (24.69, -5.64),
                (26.17, -4.30),
                (28.36, -0.95),
                (30.45, 6.77),
                (29.11, 12.62),
                (26.40, 16.82),
                (22.69, 20.17),
                (19.91, 21.30),
            ]
            .iter()
            .map(|&(x, y)| (Click { x, y }, geometric))
            .collect(),
        );
        let t = drawn(&mut doc, parking);
        let settings = FreeSteer {
            speed_kmh: 10.0,
            ..FreeSteer::default()
        };
        let missed = |doc: &mut FakeDoc, miss_tolerance: f64| {
            let options = SimulationOptions { miss_tolerance };
            let r = simulated_with(doc, &t, settings, options);
            assert_eq!(r.simulation_options, options);
            assert_eq!(store::load(doc, &r.id).unwrap().simulation_options, options);
            Simulation::of(&r, &settings)
                .unwrap()
                .simulated
                .missed
                .len()
        };
        let (narrow, wide) = (missed(&mut doc, 0.01), missed(&mut doc, 1.0));
        assert!(narrow > wide, "{narrow} vs {wide}");
    }

    #[test]
    fn simulating_again_replaces_the_simulation_without_duplicating_it() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, parking());
        let once = simulated(&mut doc, &first, FreeSteer::default());
        let count = simulation_layer(&doc).len();
        let twice = simulated(&mut doc, &once, FreeSteer::default());
        assert_eq!(simulation_layer(&doc).len(), count);
        only(&doc, &twice);
        let faster = FreeSteer {
            speed_kmh: 20.0,
            ..FreeSteer::default()
        };
        let other = simulated(&mut doc, &twice, faster);
        assert_eq!(
            store::load(&doc, &first.id).unwrap().simulation,
            Some(faster)
        );
        only(&doc, &other);
    }

    /// `doc` tiene exactamente `t`, sin simulación ni entidades en su capa.
    fn simulation_cleared(doc: &FakeDoc, t: &Trajectory) {
        assert_eq!(t.simulation, None);
        only(doc, t);
        assert!(simulation_layer(doc).is_empty(), "entidades huérfanas");
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn editing_a_point_clears_the_simulation() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(
            &mut doc,
            trajectory("", &[(20.0, 0.0), (40.0, 4.0), (60.0, 4.0)]),
        );
        let r = simulated(&mut doc, &first, FreeSteer::default());
        assert!(!simulation_layer(&doc).is_empty());
        let groups = doc.undo_groups.len();
        let mailbox = Mailbox::default();
        let (_, step) = edit(&mut doc, &mailbox, &r, (40.5, 3.0), (40.0, 8.0));
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        simulation_cleared(&doc, &moved);
        one_more_steerline_step(&doc, groups);
    }

    #[test]
    fn changing_the_vehicle_clears_the_simulation() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0), (40.0, 4.0)]));
        let r = simulated(&mut doc, &first, FreeSteer::default());
        let other = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id != first.vehicle.id)
            .unwrap();
        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, other, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(r.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        simulation_cleared(&doc, &changed);
    }

    #[test]
    fn removing_the_last_segment_clears_the_simulation() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(
            &mut doc,
            trajectory("", &[(20.0, 0.0), (40.0, 0.0), (60.0, 5.0)]),
        );
        let r = simulated(&mut doc, &first, FreeSteer::default());
        let mailbox = Mailbox::default();
        let mut c = RemoveLast::start(&mut doc, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(r.entities[0]), pt(0.0, 0.0));
        let shorter = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        simulation_cleared(&doc, &shorter);
    }

    #[test]
    fn the_stamp_keeps_the_simulation_and_shows_its_settings() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0), (40.0, 4.0)]));
        let settings = FreeSteer {
            speed_kmh: 15.0,
            ..FreeSteer::default()
        };
        let r = simulated(&mut doc, &first, settings);
        let count = simulation_layer(&doc).len();
        let mailbox = Mailbox::default();
        let stamped = place_stamp(&mut doc, &mailbox, &r, (0.0, -20.0));
        assert_eq!(stamped.simulation, Some(settings));
        assert_eq!(simulation_layer(&doc).len(), count);
        only(&doc, &stamped);
        let (_, texts) = stamp_parts(&doc, &stamped.id);
        assert!(texts.iter().any(|t| t == "Velocidad: 15 km/h"), "{texts:?}");
    }

    /// La primera simulación o el primer perfil que se aceptan en un dibujo
    /// sin norma guardan la suya en el dibujo, en el mismo paso de deshacer:
    /// desde ahí, el dibujo la conserva aunque cambie la predeterminada. Una
    /// norma ya guardada no se toca.
    #[test]
    fn the_first_simulation_or_profile_keeps_its_standard_in_the_drawing() {
        use steerline_engine::side_friction::Standard;
        let mut doc = FakeDoc::with_insunits(6);
        doc.undoable = true;
        let first = drawn(&mut doc, parking());
        assert_eq!(crate::standard::load(&doc), Ok(None));
        let aashto = FreeSteer {
            standard: Standard::Aashto,
            ..FreeSteer::default()
        };
        let groups = doc.undo_groups.len();
        let after = simulated(&mut doc, &first, aashto);
        assert_eq!(crate::standard::load(&doc), Ok(Some(Standard::Aashto)));
        assert_eq!(doc.undo_groups.len(), groups + 1, "en el mismo paso");
        // Otra simulación no cambia la norma guardada.
        let spain = FreeSteer {
            standard: Standard::Es31Ic,
            ..FreeSteer::default()
        };
        simulated(&mut doc, &after, spain);
        assert_eq!(crate::standard::load(&doc), Ok(Some(Standard::Aashto)));
        // Deshacer las dos simulaciones deja el dibujo sin norma, como estaba.
        doc.undo();
        doc.undo();
        assert_eq!(crate::standard::load(&doc), Ok(None));
        // Un perfil, igual.
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, parking());
        let before = store::load(&doc, &first.id).unwrap();
        let profile = crate::profile::Profile {
            settings: steerline_engine::speed::SpeedSettings {
                standard: Standard::Es31Ic,
                ..steerline_engine::speed::SpeedSettings::default()
            },
            marks_every: 10.0,
            at: Click { x: 0.0, y: -20.0 },
        };
        apply(&mut doc, Change::Profile { before, profile }).unwrap();
        assert_eq!(crate::standard::load(&doc), Ok(Some(Standard::Es31Ic)));
    }

    /// Una tabla que guardó una versión más nueva tampoco se toca: ni una
    /// simulación ni un perfil la reemplazan por la suya.
    #[test]
    fn a_simulation_or_profile_leaves_a_table_saved_by_a_newer_steerline() {
        use crate::standard::Unreadable;
        use steerline_engine::side_friction::Standard;
        let newer = r#"{"version":1,"standard":"otra"}"#;
        let mut doc = FakeDoc::with_insunits(6);
        crate::standard::save_text(&mut doc, newer);
        let first = drawn(&mut doc, parking());
        let aashto = FreeSteer {
            standard: Standard::Aashto,
            ..FreeSteer::default()
        };
        simulated(&mut doc, &first, aashto);
        assert_eq!(crate::standard::load(&doc), Err(Unreadable::Newer));
        let mut doc = FakeDoc::with_insunits(6);
        crate::standard::save_text(&mut doc, newer);
        let first = drawn(&mut doc, parking());
        let before = store::load(&doc, &first.id).unwrap();
        let profile = crate::profile::Profile {
            settings: steerline_engine::speed::SpeedSettings {
                standard: Standard::Es31Ic,
                ..steerline_engine::speed::SpeedSettings::default()
            },
            marks_every: 10.0,
            at: Click { x: 0.0, y: -20.0 },
        };
        apply(&mut doc, Change::Profile { before, profile }).unwrap();
        assert_eq!(crate::standard::load(&doc), Err(Unreadable::Newer));
    }

    #[test]
    fn deleting_a_simulated_trajectory_leaves_nothing_on_the_simulation_layer() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, parking());
        let r = simulated(&mut doc, &first, FreeSteer::default());
        assert!(!simulation_layer(&doc).is_empty());
        let groups = doc.undo_groups.len();
        let mailbox = Mailbox::default();
        let mut c = Delete::start(&mut doc, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(r.entities[0]), pt(0.0, 0.0));
        assert_eq!(finish(step, &mailbox, &mut doc).unwrap(), None);
        assert!(simulation_layer(&doc).is_empty(), "entidades huérfanas");
        assert_eq!(doc.doc.entities().count(), 0);
        assert_eq!(doc.record_count(), 0);
        one_more_steerline_step(&doc, groups);
    }

    #[test]
    fn a_template_is_not_simulated() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn_template(&mut doc, vehicle_named(COROLLA), a_template());
        let before = store::load(&doc, &t.id).unwrap();
        let groups = doc.undo_groups.len();
        let error = apply(
            &mut doc,
            Change::Simulate {
                before,
                settings: FreeSteer::default(),
                options: SimulationOptions::default(),
            },
        )
        .unwrap_err();
        assert_eq!(error, template_not_simulated());
        assert_eq!(doc.undo_groups.len(), groups);
        only(&doc, &t);
        assert!(simulation_layer(&doc).is_empty());
    }

    #[test]
    fn the_articulated_bus_at_30_kmh_has_red_silhouettes_in_the_simulation_like_the_drawing() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory("", &[]);
        t.vehicle = vehicle_named("redevu-bus-articulado-clase-c");
        // Un máximo de articulación bajo, para que también el giro más
        // abierto de la simulación lo pase.
        t.vehicle.max_articulation = Some(5f64.to_radians());
        t.set_steps(
            [(30.0, 0.0), (60.0, 30.0), (60.0, 80.0)]
                .into_iter()
                .map(|(x, y)| (Click { x, y }, Steering::Geometric { radius: None }))
                .collect(),
        );
        let first = drawn(&mut doc, t);
        let red = |outlines: &[Shape]| {
            outlines
                .iter()
                .filter(|(_, color, closed)| *closed && *color == Color::Index(1))
                .count()
        };
        assert!(red(&drawing_on(&doc, &first, draw::LAYER_VEHICLE)) > 0);
        let r = simulated(
            &mut doc,
            &first,
            FreeSteer {
                speed_kmh: 30.0,
                ..FreeSteer::default()
            },
        );
        assert!(red(&drawing_on(&doc, &r, draw::LAYER_SIMULATION)) > 0);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    /// Un tramo que vuelve a partir tras un clic no alcanzado empieza con el
    /// vehículo como lo deja ahí la trayectoria dibujada (sus unidades
    /// giradas), no alineado: son las posturas del final de la simulación de
    /// lo dibujado hasta ese punto.
    #[test]
    fn a_stretch_after_a_missed_click_starts_as_the_drawing_leaves_the_vehicle() {
        use steerline_engine::kinematics::simulate;
        let t = parking();
        let sim = Simulation::of(&t, &FreeSteer::default()).unwrap();
        assert_eq!(sim.simulated.missed, vec![1, 2, 3, 4, 5, 6, 10, 11]);
        assert_eq!(sim.stretches.len(), sim.simulated.stretches.len());
        let (drawn, steps) = geometry::drawn_steps(
            &t.vehicle,
            t.start,
            0.0,
            &t.steps(),
            &t.trails,
            &t.node_ends(),
        );
        let mut turned = 0;
        for (k, stretch) in sim.stretches.iter().enumerate().skip(1) {
            let from = steps[sim.simulated.missed[k - 1]].s_end.unwrap();
            let head = steerline_engine::path::Path {
                start: drawn.start,
                segments: geometry::truncated(&drawn.segments, from),
            };
            let frames = simulate(&t.vehicle, &head, geometry::STEP);
            let want = &frames.last().unwrap().units;
            // Las del inicio del tramo: las de su primera planta.
            assert_eq!(stretch.plans[0].s, 0.0, "tramo {k}");
            for (p, q) in want.iter().zip(&stretch.plans[0].units) {
                assert!(
                    (p.axle.0 - q.axle.0).hypot(p.axle.1 - q.axle.1) < 1e-6,
                    "tramo {k}: {p:?} / {q:?}"
                );
                assert!((p.heading - q.heading).abs() < 1e-6, "tramo {k}");
            }
            // El centro del eje delantero, en el inicio del tramo.
            let start = sim.simulated.stretches[k].start;
            let axle = stretch.axle[0];
            assert!((axle.0 - start.x).hypot(axle.1 - start.y) < 1e-6);
            if (stretch.plans[0].units[0].heading - start.heading).abs() > 1e-3 {
                turned += 1;
            }
            // Cada clic que termina en el tramo (tras el no alcanzado del que
            // parte, hasta el siguiente no alcanzado o el último) tiene una
            // planta donde termina, contado desde el inicio del tramo.
            let end = sim.simulated.missed.get(k).map_or(steps.len(), |&i| i + 1);
            for step in &steps[sim.simulated.missed[k - 1] + 1..end] {
                let Some(s_end) = step.s_end else {
                    continue;
                };
                let at = s_end - from;
                assert!(
                    stretch
                        .plans
                        .iter()
                        .any(|p| (p.s - at).abs() <= geometry::STEP),
                    "tramo {k}: sin planta a {at} m de su inicio"
                );
            }
        }
        assert!(turned > 0, "ningún tramo parte con la carrocería girada");
    }

    /// A dragged trajectory: seven trail steps, user clicks at steps 1, 4 and 6.
    fn dragged() -> Trajectory {
        let mut t = trajectory(
            "",
            &[
                (3.0, 0.0),
                (6.0, 0.4),
                (9.0, 1.0),
                (12.0, 1.8),
                (15.0, 3.0),
                (18.0, 4.5),
                (21.0, 6.5),
            ],
        );
        t.steering = vec![Steering::Follow { radius: None }; 7];
        t.nodes = vec![false, true, false, false, true, false, true];
        t
    }

    /// `EDIT` de dos clics Libre nuevos con el bus de 12 m: el clic 2 llevado
    /// a (20; 0), que desde el arco tangente hasta el clic 1 (12; −1,5) queda
    /// dentro del círculo de giro, pero que el bus alcanza girando el volante
    /// detenido en el clic 1. La vista previa no lo marca en rojo y el cambio
    /// lo dibuja; el clic 1 no cambia.
    #[test]
    fn editing_a_libre_click_steers_it_stopped_from_the_one_before() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory("", &[(12.0, -1.5), (30.0, 0.0)]);
        t.vehicle = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "aashto-bus-12")
            .unwrap();
        t.steering = vec![Steering::Waypoint { radius: None }; 2];
        let first = drawn(&mut doc, t);
        let mailbox = Mailbox::default();
        let mut e = EditNodes::start(&mut doc, mailbox.open(0)).unwrap();
        e.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        e.on_point(pt(30.0, 0.0));
        let red = |w: &PreviewWire| w.color() == Some(WARNING_COLOR);
        let preview = e.on_cursor_move(pt(20.0, 0.0));
        assert!(!preview.iter().any(red), "{preview:?}");
        let moved = finish(e.on_point(pt(20.0, 0.0)), &mailbox, &mut doc)
            .unwrap()
            .unwrap();
        assert_eq!(moved.clicks[1], Click { x: 20.0, y: 0.0 });
        assert_eq!(moved.steering, first.steering);
        let path = crate::geometry::trajectory_path(&moved);
        let end = steerline_engine::path::end_pose(path.start, &path.segments);
        assert!(
            end.x.hypot(end.y) > 0.0 && (end.x - 20.0).hypot(end.y) < 1e-9,
            "{end:?}"
        );
        let walked = crate::geometry::walk(
            &moved.vehicle,
            moved.start,
            moved.start_steer(),
            &moved.steps(),
            &moved.trails,
        );
        assert_eq!(walked.len(), 2);
        // El clic 2 parte del clic 1 como lo dejó el tramo de siempre.
        let before = crate::geometry::walk(
            &first.vehicle,
            first.start,
            first.start_steer(),
            &first.steps(),
            &first.trails,
        );
        assert!((walked[1].at.x - 12.0).hypot(walked[1].at.y + 1.5) < 1e-9);
        assert_eq!(walked[0], before[0]);
        assert_eq!(
            (walked[1].at, walked[1].steer),
            (before[1].at, before[1].steer)
        );
        assert!(matches!(
            walked[1].solved,
            Solved::Segments(ref s) if matches!(s[0], steerline_engine::path::Segment::Pivot { .. })
        ));
    }

    /// La vista previa de `EDIT` dibuja lo que dará el clic, también cuando
    /// mover un punto deja un clic posterior sin alcanzar: el recorrido de la
    /// trayectoria que resulta, con los clics que quedan.
    #[test]
    fn the_edit_preview_draws_what_the_edit_gives() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory("", &[(20.0, 0.0), (40.0, 4.0), (60.0, 4.0), (64.0, 10.0)]);
        t.steering = vec![Steering::Waypoint { radius: None }; 4];
        let first = drawn(&mut doc, t);
        let mailbox = Mailbox::default();
        // Con los clics Libre que giran detenidos, el clic 2 a (40; 3) deja
        // alcanzar todos, y a (58; −2) deja el 3 dentro del círculo de giro.
        for (to, drops) in [((40.0, 3.0), false), ((58.0, -2.0), true)] {
            let mut e = EditNodes::start(&mut doc, mailbox.open(0)).unwrap();
            e.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
            e.on_point(pt(40.0, 4.0));
            let preview = e.on_cursor_move(pt(to.0, to.1));
            let (after, settled) = e.moved(&first, Click { x: to.0, y: to.1 });
            assert_eq!(
                !settled.dropped.is_empty(),
                drops,
                "{to:?}: {:?}",
                settled.dropped
            );
            let path = solve_path_from(
                &after.vehicle,
                after.start,
                after.start_steer(),
                &settled.steps,
                &settled.trails,
            );
            let want = geometry::bounded_wires_from(
                &after.vehicle,
                crate::drive::DEFAULT_FRAME_EVERY,
                1.0 / after.meters_per_unit,
                &path,
                e.reach,
                &[],
                after.initial_poses().as_deref(),
                None,
            );
            assert_eq!(
                format!("{:?}", &preview[..want.len()]),
                format!("{want:?}"),
                "{to:?}"
            );
        }
    }

    /// La vista previa de `EDIT` de una trayectoria desenganchada conserva el
    /// punto: el conjunto hasta el final de su clic y el tractor solo después,
    /// como lo dibujará el clic.
    #[test]
    fn the_edit_preview_keeps_the_uncoupling_point() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory("", &[(20.0, 0.0), (40.0, 4.0), (60.0, 4.0)]);
        t.vehicle = vehicle_named("aashto-wb-19");
        t.uncoupled_at = Some(2);
        let first = drawn(&mut doc, t);
        let mailbox = Mailbox::default();
        let mut e = EditNodes::start(&mut doc, mailbox.open(0)).unwrap();
        e.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        e.on_point(pt(60.0, 4.0));
        let preview = e.on_cursor_move(pt(62.0, 8.0));
        let (after, _) = e.moved(&first, Click { x: 62.0, y: 8.0 });
        assert_eq!(after.uncoupled_at, Some(2));
        let walked = geometry::walk(
            &after.vehicle,
            after.start,
            after.start_steer(),
            &after.steps(),
            &after.trails,
        );
        let ends = geometry::walked_ends(&walked, &after.node_ends());
        let solved = geometry::solve_path_nodes(
            &after.vehicle,
            after.start,
            after.start_steer(),
            &after.steps(),
            &after.trails,
            &after.node_ends(),
        );
        assert_eq!(ends, solved.1);
        let cut = geometry::cut_from(&ends, 2);
        assert!(cut.is_some());
        let path = geometry::walked_path(after.start, &walked);
        let want = |cut| {
            geometry::bounded_wires_from(
                &after.vehicle,
                crate::drive::DEFAULT_FRAME_EVERY,
                1.0 / after.meters_per_unit,
                &path,
                e.reach,
                &[],
                after.initial_poses().as_deref(),
                cut,
            )
        };
        assert_eq!(
            format!("{:?}", &preview[..want(cut).len()]),
            format!("{:?}", want(cut))
        );
        assert_ne!(
            format!("{:?}", &preview[..want(None).len()]),
            format!("{:?}", want(None))
        );
    }

    #[test]
    fn editing_a_dragged_trajectory_offers_only_the_user_clicks() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, dragged());
        assert_eq!(nodes(&first).len(), 1 + 3);
        assert_eq!(nodes(&first)[2], first.clicks[4]);
        let mailbox = Mailbox::default();
        let mut e = EditNodes::start(&mut doc, mailbox.open(0)).unwrap();
        e.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let circles = e
            .on_cursor_move(pt(10.0, 1.0))
            .into_iter()
            .filter(|w| matches!(w, PreviewWire::Circle { .. }))
            .count();
        assert_eq!(circles, 4, "el punto inicial y tres clics");
        // Un punto del rastro no se elige: el más cercano es un nodo.
        assert_eq!(nearest(&first, Click { x: 13.0, y: 2.0 }), 2);
    }

    #[test]
    fn moving_a_user_click_moves_only_that_step_and_keeps_the_nodes() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, dragged());
        let mailbox = Mailbox::default();
        let near = first.clicks[4];
        let (_, step) = edit(&mut doc, &mailbox, &first, (near.x, near.y), (15.0, 3.1));
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(moved.clicks[4], Click { x: 15.0, y: 3.1 });
        for i in [0, 1, 2, 3, 5, 6] {
            assert_eq!(moved.clicks[i], first.clicks[i], "paso {i}");
        }
        assert_eq!(moved.nodes, first.nodes);
        assert_eq!(moved.steering, first.steering);
        only(&doc, &moved);
    }

    #[test]
    fn removing_the_last_segment_of_a_dragged_trajectory_removes_the_whole_user_click() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, dragged());
        let groups = doc.undo_groups.len();
        let mailbox = Mailbox::default();
        let mut r = RemoveLast::start(&mut doc, mailbox.open(0)).unwrap();
        let step = r.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let shorter = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        // El último clic del usuario era el paso 6; el anterior, el 4: quedan 0..=4.
        assert_eq!(shorter.clicks, first.clicks[..5].to_vec());
        assert_eq!(shorter.steering.len(), 5);
        assert_eq!(shorter.nodes, vec![false, true, false, false, true]);
        only(&doc, &shorter);
        one_more_steerline_step(&doc, groups);

        // Quitar de nuevo deja el primer clic con su rastro; ya no se puede más.
        let mut r = RemoveLast::start(&mut doc, mailbox.open(0)).unwrap();
        let step = r.on_object_pick(Handle::new(shorter.entities[0]), pt(0.0, 0.0));
        let again = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(again.clicks, first.clicks[..2].to_vec());
        assert_eq!(again.nodes, vec![false, true]);
        let mut r = RemoveLast::start(&mut doc, mailbox.open(0)).unwrap();
        assert!(matches!(
            r.on_object_pick(Handle::new(again.entities[0]), pt(0.0, 0.0)),
            CommandStep::NeedPoint
        ));
        assert!(r.prompt().contains("un solo tramo"), "{}", r.prompt());
    }

    #[test]
    fn changing_the_vehicle_of_a_dragged_trajectory_keeps_its_nodes() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, dragged());
        let other = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id != first.vehicle.id)
            .unwrap();
        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, other.clone(), mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(changed.vehicle, other);
        assert_eq!(changed.clicks, first.clicks);
        assert_eq!(changed.nodes, first.nodes);
        assert_eq!(changed.steering, first.steering);
        assert_eq!(store::load(&doc, &first.id).unwrap().nodes, first.nodes);
    }

    /// A dragged trajectory with `nodes` marking the user clicks.
    fn trail(points: &[(f64, f64)], nodes: &[bool]) -> Trajectory {
        let mut t = trajectory("", points);
        t.steering = vec![Steering::Follow { radius: None }; points.len()];
        t.nodes = nodes.to_vec();
        t
    }

    /// `trail` drawn and redone with another vehicle, and its drawing.
    fn redone_with_other_vehicle(t: Trajectory) -> (Trajectory, FakeDoc) {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, t);
        let other = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id != first.vehicle.id)
            .unwrap();
        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, other, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        only(&doc, &changed);
        (changed, doc)
    }

    #[test]
    fn a_missed_node_shortens_its_click_when_the_vehicle_changes() {
        // Clics: [0 1*] [2 3*] [4*]; el paso 3 queda detrás del 2.
        let t = trail(
            &[
                (10.0, 0.0),
                (20.0, 0.0),
                (30.0, 0.0),
                (29.0, 0.0),
                (60.0, 0.0),
            ],
            &[false, true, false, true, true],
        );
        let (changed, doc) = redone_with_other_vehicle(t.clone());
        assert_eq!((&changed.clicks, &changed.nodes), (&t.clicks, &t.nodes));
        // El clic 2 termina en su último paso que se conduce, con su silueta, y de
        // ahí sale su marca.
        let marks = misses(&doc.doc, &changed);
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert!(near(marks[0][0], (30.0, 0.0)) && near(marks[0][1], (29.0, 0.0)));
        let at: Vec<f64> = Geometry::of(&changed).plans.iter().map(|p| p.s).collect();
        assert_eq!(at.len(), 4, "{at:?}");
        assert!((at[2] - 30.0).abs() <= geometry::STEP, "{at:?}");
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn a_missed_last_node_ends_the_path_at_the_last_step_driven() {
        // El último paso queda detrás del anterior.
        let t = trail(
            &[(10.0, 0.0), (20.0, 0.0), (30.0, 0.0), (29.0, 0.0)],
            &[false, true, false, true],
        );
        let (changed, doc) = redone_with_other_vehicle(t);
        assert_eq!(misses(&doc.doc, &changed).len(), 1);
        let geometry = Geometry::of(&changed);
        assert!((geometry.plans.last().unwrap().s - 30.0).abs() < 1e-6);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    /// Simular llega hasta donde llega lo dibujado también si el último clic se acortó: si
    /// no, el final del recorrido quedaría sin simular, y sin comparar con los obstáculos.
    #[test]
    fn a_simulation_reaches_the_end_of_a_shortened_last_click() {
        let t = trail(
            &[(10.0, 0.0), (20.0, 0.0), (30.0, 0.0), (29.0, 0.0)],
            &[false, true, false, true],
        );
        let (changed, _) = redone_with_other_vehicle(t);
        let simulation = Simulation::of(&changed, &FreeSteer::default()).unwrap();
        assert!(simulation.simulated.missed.is_empty());
        let [stretch] = simulation.stretches.as_slice() else {
            panic!("{} tramos", simulation.stretches.len());
        };
        let end = stretch.frames.last().unwrap().s;
        assert!((end - 30.0).abs() < 1e-6, "simula {end} m");
        assert_eq!(stretch.plans.len(), Geometry::of(&changed).plans.len());
    }

    /// Un paso `Follow` se resuelve como el Libre geométrico: con un vehículo
    /// de radio mínimo mayor, un punto del rastro puede quedar dentro de su
    /// círculo de giro. `VEHICLE` lo salta y sigue al siguiente, sin marca: no es
    /// un clic del usuario.
    #[test]
    fn a_bigger_vehicle_skips_a_trail_point_inside_its_turning_circle() {
        let mut doc = FakeDoc::with_insunits(6);
        // Desde (20; 0) hacia +X, un arco de 9,3 m de radio y 60° hasta el
        // paso 2: lo alcanza el E12 (9,16 m), no el O 500 U (9,83 m).
        let (radius, theta) = (9.3_f64, 30.0_f64.to_radians());
        let tight = (
            20.0 + 2.0 * radius * theta.sin() * theta.cos(),
            -2.0 * radius * theta.sin() * theta.sin(),
        );
        let t = trail(
            &[(10.0, 0.0), (20.0, 0.0), tight, (60.0, -4.65)],
            &[false, true, false, true],
        );
        let first = drawn(&mut doc, t);
        assert!(first.vehicle.min_front_axle_radius() < radius);
        let bigger = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "mercedes-benz-o500u")
            .unwrap();
        assert!(bigger.min_front_axle_radius() > radius);
        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, bigger, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let changed = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(
            (&changed.clicks, &changed.nodes),
            (&first.clicks, &first.nodes)
        );
        let walked = geometry::settle_from(
            &changed.vehicle,
            changed.start,
            0.0,
            &changed.steps(),
            &changed.trails,
        );
        assert_eq!(walked.dropped.iter().map(|d| d.0).collect::<Vec<_>>(), [2]);
        assert!(misses(&doc.doc, &changed).is_empty());
        let end = path_vertices(&doc, &changed).pop().unwrap();
        assert!(near((end.0, end.1), (60.0, -4.65)), "{end:?}");
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        only(&doc, &changed);
    }

    #[test]
    fn a_missed_click_with_a_single_step_is_marked_too() {
        // El clic 2 es un solo paso, detrás del vehículo, con un rastro antes.
        let t = trail(
            &[(10.0, 0.0), (20.0, 0.0), (15.0, 0.0)],
            &[false, true, true],
        );
        let (changed, doc) = redone_with_other_vehicle(t.clone());
        assert_eq!((&changed.clicks, &changed.nodes), (&t.clicks, &t.nodes));
        let marks = misses(&doc.doc, &changed);
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert!(near(marks[0][0], (20.0, 0.0)) && near(marks[0][1], (15.0, 0.0)));
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn moving_a_user_click_can_miss_a_later_node_and_shorten_its_click() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(
            &mut doc,
            trail(
                &[
                    (10.0, 0.0),
                    (20.0, 0.0),
                    (30.0, 0.0),
                    (32.0, 0.0),
                    (60.0, 0.0),
                ],
                &[false, true, false, true, true],
            ),
        );
        let mailbox = Mailbox::default();
        // El clic 1 en (20; 1) deja al vehículo en (30; 0) con rumbo −23°: el
        // paso 3, (32; 0), a 2 m, queda dentro del círculo de giro.
        let (_, step) = edit(&mut doc, &mailbox, &first, (20.0, 0.0), (20.0, 1.0));
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!((moved.clicks.len(), &moved.nodes), (5, &first.nodes));
        assert_eq!(moved.clicks[1], Click { x: 20.0, y: 1.0 });
        let marks = misses(&doc.doc, &moved);
        assert_eq!(marks.len(), 1, "{marks:?}");
        assert!(near(marks[0][0], (30.0, 0.0)) && near(marks[0][1], (32.0, 0.0)));
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        only(&doc, &moved);
    }

    #[test]
    fn moving_a_user_click_can_miss_the_last_node_of_a_trajectory() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(
            &mut doc,
            trail(
                &[(10.0, 0.0), (20.0, 0.0), (30.0, 0.0), (32.0, 0.0)],
                &[false, true, false, true],
            ),
        );
        let mailbox = Mailbox::default();
        let (_, step) = edit(&mut doc, &mailbox, &first, (20.0, 0.0), (20.0, 1.0));
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!((moved.clicks.len(), &moved.nodes), (4, &first.nodes));
        assert_eq!(misses(&doc.doc, &moved).len(), 1);
        only(&doc, &moved);
    }

    #[test]
    fn the_too_long_error_numbers_user_clicks() {
        let t = trail(
            &[(3.0, 0.0), (6.0, 0.0), (9.0, 0.0), (5000.0, 0.0)],
            &[false, false, true, true],
        );
        let mut doc = FakeDoc::with_insunits(6);
        let err = redraw(&mut doc, &t).unwrap_err();
        assert!(err.contains("hasta el punto 2"), "{err}");
    }

    /// Una trayectoria del `aashto-wb-19` entero (tracto y semirremolque) por
    /// `clicks`.
    fn wb19(clicks: &[(f64, f64)]) -> Trajectory {
        let mut t = trajectory("", clicks);
        t.vehicle = vehicle_named("aashto-wb-19");
        t
    }

    /// Desengancha `t` en el punto más cercano a `near` con `STLN UNCOUPLE` y
    /// devuelve lo que escribió.
    fn uncouple_near(doc: &mut FakeDoc, t: &Trajectory, near: (f64, f64)) -> Trajectory {
        let mailbox = Mailbox::default();
        let mut c = Uncouple::start(doc, mailbox.open(0)).unwrap();
        let picked = c.on_object_pick(Handle::new(t.entities[0]), pt(0.0, 0.0));
        assert!(matches!(picked, CommandStep::NeedPoint), "{picked:?}");
        let step = c.on_point(pt(near.0, near.1));
        finish(step, &mailbox, doc).unwrap().unwrap()
    }

    #[test]
    fn uncoupling_asks_for_the_point_and_keeps_the_whole_vehicle() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, wb19(&[(20.0, 0.0), (40.0, 4.0)]));
        let groups = doc.undo_groups.len();
        let mailbox = Mailbox::default();
        let mut c = Uncouple::start(&mut doc, mailbox.open(0)).unwrap();
        assert!(c.needs_object_pick());
        assert_eq!(c.prompt(), "Elija la trayectoria a desenganchar:");
        assert!(matches!(
            c.on_object_pick(Handle::new(first.entities[1]), pt(0.0, 0.0)),
            CommandStep::NeedPoint
        ));
        assert!(!c.needs_object_pick());
        assert_eq!(c.prompt(), "Elija el punto donde desenganchar:");
        let marks = format!("{:?}", node_marks(&first, Click { x: 19.0, y: 1.0 }));
        assert_eq!(format!("{:?}", c.on_cursor_move(pt(19.0, 1.0))), marks);
        let redone = finish(c.on_point(pt(19.0, 1.0)), &mailbox, &mut doc)
            .unwrap()
            .unwrap();
        assert_eq!(redone.uncoupled_at, Some(1));
        assert_eq!(
            (&redone.vehicle, &redone.clicks, &redone.id),
            (&first.vehicle, &first.clicks, &first.id)
        );
        let stored = store::load(&doc, &first.id).unwrap();
        assert_eq!(stored, redone);
        only(&doc, &stored);
        one_more_steerline_step(&doc, groups);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn uncoupling_a_template_keeps_it_a_template() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn_template(&mut doc, vehicle_named("aashto-wb-19"), a_template());
        let alone = uncouple_near(&mut doc, &first, (first.start.x, first.start.y));
        assert_eq!(alone.uncoupled_at, Some(0));
        assert_eq!(
            (alone.template, &alone.vehicle, alone.steps()),
            (first.template, &first.vehicle, first.steps())
        );
        assert_eq!(store::load(&doc, &first.id).unwrap(), alone);
    }

    #[test]
    fn uncoupling_again_moves_the_point_and_the_same_point_changes_nothing() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, wb19(&[(20.0, 0.0), (40.0, 4.0)]));
        let once = uncouple_near(&mut doc, &first, (20.0, 0.0));
        assert_eq!(once.uncoupled_at, Some(1));
        let twice = uncouple_near(&mut doc, &once, (40.0, 4.0));
        assert_eq!(twice.uncoupled_at, Some(2));
        let groups = doc.undo_groups.len();
        let mailbox = Mailbox::default();
        let mut c = Uncouple::start(&mut doc, mailbox.open(0)).unwrap();
        c.on_object_pick(Handle::new(twice.entities[0]), pt(0.0, 0.0));
        assert!(matches!(c.on_point(pt(40.0, 4.0)), CommandStep::Done));
        assert!(mailbox.is_empty());
        assert_eq!(doc.undo_groups.len(), groups);
        assert_eq!(store::load(&doc, &twice.id).unwrap(), twice);
    }

    #[test]
    fn editing_removing_or_changing_the_vehicle_keeps_or_drops_the_point() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(
            &mut doc,
            Trajectory {
                uncoupled_at: Some(2),
                ..wb19(&[(20.0, 0.0), (40.0, 4.0), (60.0, 4.0)])
            },
        );
        let mailbox = Mailbox::default();
        let (_, step) = edit(&mut doc, &mailbox, &first, (60.0, 4.0), (62.0, 8.0));
        let edited = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(edited.uncoupled_at, Some(2));
        let shorter = apply(&mut doc, Change::RemoveLast(edited.clone()))
            .unwrap()
            .unwrap();
        assert_eq!(shorter.uncoupled_at, Some(2));
        let shortest = apply(&mut doc, Change::RemoveLast(shorter))
            .unwrap()
            .unwrap();
        assert_eq!(shortest.uncoupled_at, None);
        let point_with = |v: &Vehicle| match redo_with(v, edited.clone(), false).unwrap() {
            Change::Redo { after, .. } => after.uncoupled_at,
            other => panic!("{other:?}"),
        };
        assert_eq!(
            point_with(&vehicle_named("redevu-bus-articulado-clase-c")),
            Some(2)
        );
        assert_eq!(
            point_with(&steerline_engine::library::builtin().remove(0)),
            None
        );
    }

    #[test]
    fn an_uncoupled_path_survives_reopening_and_undo() {
        let mut doc = FakeDoc::with_insunits(6);
        doc.undoable = true;
        let first = drawn(&mut doc, wb19(&[(20.0, 0.0), (40.0, 4.0)]));
        let silhouettes = |doc: &FakeDoc, id: &str| {
            doc.doc
                .entities()
                .filter(|e| {
                    store::id_of(e).as_deref() == Some(id)
                        && e.common().layer == draw::LAYER_VEHICLE
                })
                .count()
        };
        let before = silhouettes(&doc, &first.id);
        let uncoupled = uncouple_near(&mut doc, &first, (20.0, 0.0));
        let n = silhouettes(&doc, &uncoupled.id);
        // Después del punto, el tractor solo: otras siluetas.
        assert_ne!(n, before);
        for saved in [doc.saved(), doc.saved_dxf()] {
            let mut again = FakeDoc {
                doc: saved,
                ..FakeDoc::default()
            };
            let loaded = store::load(&again, &uncoupled.id).unwrap();
            assert_eq!(loaded, uncoupled);
            assert_eq!(silhouettes(&again, &loaded.id), n);
            let redrawn = redraw(&mut again, &loaded).unwrap();
            assert_eq!(redrawn.uncoupled_at, Some(1));
            assert_eq!(silhouettes(&again, &redrawn.id), n);
        }
        doc.undo();
        assert_eq!(store::load(&doc, &first.id).unwrap().uncoupled_at, None);
        // Y el dibujo vuelve a ser el del conjunto enganchado.
        assert_eq!(silhouettes(&doc, &first.id), before);
    }

    #[test]
    fn uncoupling_asks_for_a_path_first_and_rejects_a_point_that_is_not_valid() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, wb19(&[(20.0, 0.0), (40.0, 4.0)]));
        let mailbox = Mailbox::default();
        let mut c = Uncouple::start(&mut doc, mailbox.open(0)).unwrap();
        // Un punto antes de elegir la trayectoria: la pide.
        assert!(matches!(c.on_point(pt(20.0, 0.0)), CommandStep::NeedPoint));
        assert!(c.prompt().starts_with(&pick_an_entity()), "{}", c.prompt());
        assert!(c.needs_object_pick());
        let picked = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        assert!(matches!(picked, CommandStep::NeedPoint), "{picked:?}");
        assert!(!c.needs_object_pick());
        // Un punto que no es un número.
        assert!(matches!(
            c.on_point([f64::NAN, 0.0, 0.0]),
            CommandStep::NeedPoint
        ));
        let not_valid = tr!("common", "point-not-valid");
        assert!(c.prompt().starts_with(&not_valid), "{}", c.prompt());
        assert!(mailbox.is_empty());
        assert_eq!(store::load(&doc, &first.id).unwrap(), first);
    }

    #[test]
    fn uncoupling_a_rigid_vehicle_says_it_has_no_trailer() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(20.0, 0.0), (40.0, 4.0)]));
        assert_eq!(first.vehicle.units.len(), 1);
        let groups = doc.undo_groups.len();
        let before = store::load(&doc, &first.id).unwrap();
        let mailbox = Mailbox::default();
        let mut c = Uncouple::start(&mut doc, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        assert!(c.prompt().starts_with(&no_trailer()), "{}", c.prompt());
        assert_eq!(no_trailer(), "El vehículo no tiene remolque.");
        assert_eq!(doc.undo_groups.len(), groups);
        assert_eq!(store::load(&doc, &first.id).unwrap(), before);
    }

    /// Abre `STLN COUPLE` con `vehicles` como biblioteca y elige la primera
    /// entidad de `t`. Devuelve el comando, el paso de la elección y el buzón.
    fn couple_with(
        doc: &mut FakeDoc,
        vehicles: Vec<Vehicle>,
        t: &Trajectory,
    ) -> (Couple, CommandStep, Mailbox<Change>) {
        let mailbox = Mailbox::default();
        let mut c = Couple::start(doc, vehicles, Vec::new(), mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(t.entities[0]), pt(0.0, 0.0));
        (c, step, mailbox)
    }

    #[test]
    fn coupling_removes_the_point_in_one_undo() {
        let mut doc = FakeDoc::with_insunits(6);
        doc.undoable = true;
        let first = drawn(
            &mut doc,
            Trajectory {
                uncoupled_at: Some(1),
                ..wb19(&[(20.0, 0.0), (40.0, 4.0)])
            },
        );
        let groups = doc.undo_groups.len();
        let mailbox = Mailbox::default();
        let mut c = Couple::start(
            &mut doc,
            steerline_engine::library::builtin(),
            Vec::new(),
            mailbox.open(0),
        )
        .unwrap();
        assert_eq!(c.prompt(), "Elija la trayectoria a enganchar:");
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let whole = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(whole.uncoupled_at, None);
        assert_eq!(
            (&whole.vehicle, whole.steps()),
            (&first.vehicle, first.steps())
        );
        one_more_steerline_step(&doc, groups);
        doc.undo();
        assert_eq!(store::load(&doc, &first.id).unwrap().uncoupled_at, Some(1));
    }

    #[test]
    fn coupling_an_old_uncoupled_path_redoes_it_with_the_whole_vehicle() {
        let mut doc = FakeDoc::with_insunits(6);
        let full = vehicle_named("aashto-wb-19");
        let mut t = trajectory("", &[(20.0, 0.0), (40.0, 4.0)]);
        t.vehicle = full.without_trailers().unwrap();
        // Parte girado, como lo deja «Continuar como nueva» (`STLN BRANCH`).
        let wheelbase = t.vehicle.wheelbase();
        let heading: f64 = 0.3;
        t.initial_units = vec![[
            -wheelbase * heading.cos(),
            -wheelbase * heading.sin(),
            heading,
        ]];
        let old = drawn(&mut doc, t);
        assert_eq!(old.initial_units.len(), 1);
        let (_, step, mailbox) = couple_with(&mut doc, steerline_engine::library::builtin(), &old);
        let whole = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(whole.vehicle.id, "aashto-wb-19");
        assert_eq!(whole.vehicle.units, full.units);
        assert_eq!((whole.uncoupled_at, &whole.clicks), (None, &old.clicks));
        // Las posturas de partida eran las del tractor solo: se descartan.
        assert!(whole.initial_units.is_empty());
    }

    #[test]
    fn coupling_a_tractor_template_keeps_its_turn_and_lets_the_trailer_straighten() {
        let mut doc = FakeDoc::with_insunits(6);
        let full = vehicle_named("aashto-wb-19");
        let tractor = full.without_trailers().unwrap();
        let base = a_template();
        assert_eq!((base.entry, base.exit), (None, None));
        let first = drawn_template(&mut doc, tractor.clone(), base);
        let (_, step, mailbox) =
            couple_with(&mut doc, steerline_engine::library::builtin(), &first);
        let whole = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(whole.vehicle.units, full.units);
        let tpl = whole.template.expect("sigue siendo una plantilla");
        // El giro no se mueve: el recto de entrada conserva el largo del tractor.
        assert_eq!(tpl.entry, Some(vehicle_length(&tractor)));
        assert_eq!(whole.clicks[0], first.clicks[0]);
        // La salida, que no se fijó, sigue al conjunto: dos largos suyos, para
        // que el semirremolque se enderece.
        assert_eq!(tpl.exit, None);
        assert_eq!(
            exit_length(&whole.vehicle, &tpl),
            2.0 * vehicle_length(&full)
        );
        let n = whole.clicks.len();
        let (a, b) = (whole.clicks[n - 2], whole.clicks[n - 1]);
        let out = (b.x - a.x).hypot(b.y - a.y);
        assert!((out - 2.0 * vehicle_length(&full)).abs() < 1e-6, "{out}");
    }

    #[test]
    fn changing_the_vehicle_of_an_uncoupled_template_keeps_the_point_only_with_a_trailer() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn_template(&mut doc, vehicle_named("aashto-wb-19"), a_template());
        let uncoupled = Trajectory {
            uncoupled_at: Some(2),
            ..first
        };
        let redone = |v: &Vehicle| match redo_with(v, uncoupled.clone(), false).unwrap() {
            Change::Redo { after, .. } => (after.template.is_some(), after.uncoupled_at),
            other => panic!("{other:?}"),
        };
        assert_eq!(
            redone(&vehicle_named("redevu-bus-articulado-clase-c")),
            (true, Some(2))
        );
        assert_eq!(
            redone(&steerline_engine::library::builtin().remove(0)),
            (true, None)
        );
    }

    #[test]
    fn coupling_a_path_that_is_not_uncoupled_says_so() {
        let mut doc = FakeDoc::with_insunits(6);
        let attached = drawn(&mut doc, wb19(&[(20.0, 0.0)]));
        let rigid = drawn(&mut doc, trajectory("", &[(20.0, 0.0)]));
        // Un vehículo propio hecho desde el tractor del WB-19 lleva el id
        // `propio-aashto-wb-19-sin-remolque`, pero su nombre no termina en la
        // marca. La biblioteca tiene además uno propio hecho desde el WB-19
        // entero, con el id `propio-aashto-wb-19`.
        let full = vehicle_named("aashto-wb-19");
        let tractor = full.without_trailers().unwrap();
        let own = |base: &Vehicle| {
            let draft = crate::custom::Draft::of(base, &[]);
            crate::custom::build(base, &draft, &[]).unwrap().0
        };
        let mut t = trajectory("", &[(20.0, 0.0)]);
        t.vehicle = own(&tractor);
        assert_eq!(t.vehicle.id, "propio-aashto-wb-19-sin-remolque");
        let mine = drawn(&mut doc, t);
        let mut vehicles = steerline_engine::library::builtin();
        vehicles.push(own(&full));
        assert!(vehicles.iter().any(|v| v.id == "propio-aashto-wb-19"));
        for t in [&attached, &rigid, &mine] {
            let (c, step, mailbox) = couple_with(&mut doc, vehicles.clone(), t);
            assert!(matches!(step, CommandStep::NeedPoint));
            assert!(
                c.prompt()
                    .starts_with("La trayectoria no está desenganchada."),
                "{}",
                c.prompt()
            );
            assert!(mailbox.is_empty());
        }
    }

    #[test]
    fn coupling_without_the_whole_vehicle_says_which_is_missing() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory("", &[(20.0, 0.0)]);
        t.vehicle = vehicle_named("aashto-wb-19").without_trailers().unwrap();
        let old = drawn(&mut doc, t);
        let mut others: Vec<Vehicle> = steerline_engine::library::builtin()
            .into_iter()
            .filter(|v| v.id != "aashto-wb-19")
            .collect();
        let (c, step, mailbox) = couple_with(&mut doc, others.clone(), &old);
        assert!(matches!(step, CommandStep::NeedPoint));
        assert!(
            c.prompt()
                .starts_with("No hay un vehículo con id «aashto-wb-19»."),
            "{}",
            c.prompt()
        );
        assert!(mailbox.is_empty());

        // Con un `aashto-wb-19` rígido (un archivo del usuario con ese id), no
        // hay remolque que enganchar.
        let mut rigid = old.vehicle.clone();
        rigid.id = "aashto-wb-19".into();
        others.push(rigid);
        let (c, step, mailbox) = couple_with(&mut doc, others, &old);
        assert!(matches!(step, CommandStep::NeedPoint));
        assert!(c.prompt().starts_with(&no_trailer()), "{}", c.prompt());
        assert!(mailbox.is_empty());
    }

    #[test]
    fn a_redo_with_nothing_drivable_says_so_on_one_line() {
        // A single click behind the start cannot be driven with any vehicle.
        let t = trajectory("T-behind", &[(-20.0, 0.0)]);
        let vehicle = t.vehicle.clone();
        let why = match redo_with(&vehicle, t, false) {
            Err(why) => why,
            Ok(change) => panic!("{change:?}"),
        };
        assert!(why.ends_with("no tiene ningún tramo."), "{why:?}");
        assert!(!why.contains('\n') && !why.contains("  "), "{why:?}");
    }

    /// Una trayectoria que parte con el vehículo girado, como la deja
    /// «Continuar como nueva» (rumbo del cuerpo 0,3 rad, no alineado).
    fn branched(doc: &mut FakeDoc) -> Trajectory {
        let mut t = trajectory("", &[(20.0, 0.0), (40.0, 4.0), (60.0, 4.0)]);
        let wheelbase = t.vehicle.wheelbase();
        let heading: f64 = 0.3;
        t.initial_units = vec![[
            -wheelbase * heading.cos(),
            -wheelbase * heading.sin(),
            heading,
        ]];
        assert_eq!(t.initial_units.len(), t.vehicle.units.len());
        drawn(doc, t)
    }

    fn first_frame(t: &Trajectory) -> steerline_engine::kinematics::Frame {
        Geometry::of(t).frames[0].clone()
    }

    /// Moving the start point of a trajectory that starts with its units as
    /// another left them moves those units with it, without turning them; the
    /// preview shows the same.
    #[test]
    fn moving_the_start_of_a_branched_trajectory_moves_its_units() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = branched(&mut doc);
        let frame = first_frame(&first);
        let (dx, dy) = (3.0, 2.0);
        let mailbox = Mailbox::default();
        let (e, step) = edit(&mut doc, &mailbox, &first, (0.0, 0.0), (dx, dy));
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!((moved.start.x, moved.start.y), (dx, dy));
        for (a, b) in moved.initial_units.iter().zip(&first.initial_units) {
            assert!((a[0] - b[0] - dx).abs() < 1e-12 && (a[1] - b[1] - dy).abs() < 1e-12);
            assert_eq!(a[2], b[2]);
        }
        assert_eq!(moved.start_steer(), first.start_steer());
        let after = first_frame(&moved);
        for (p, q) in frame.units.iter().zip(&after.units) {
            assert!((q.axle.0 - p.axle.0 - dx).abs() < 1e-9);
            assert!((q.axle.1 - p.axle.1 - dy).abs() < 1e-9);
            assert!((q.heading - p.heading).abs() < 1e-12);
        }
        assert_eq!(store::load(&doc, &moved.id).unwrap(), moved);
        drop(e);
    }

    #[test]
    fn editing_and_removing_the_last_step_keep_the_initial_units_and_frame_zero() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = branched(&mut doc);
        let frame = first_frame(&first);
        // La partida girada es distinta de la alineada.
        let aligned = Trajectory {
            initial_units: Vec::new(),
            trails: Vec::new(),
            ..first.clone()
        };
        assert_ne!(frame, first_frame(&aligned));
        let mailbox = Mailbox::default();

        let (_, step) = edit(&mut doc, &mailbox, &first, (40.5, 3.0), (40.0, 8.0));
        let moved = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(moved.initial_units, first.initial_units);
        assert_eq!(first_frame(&moved), frame);
        assert_eq!(store::load(&doc, &first.id).unwrap(), moved);

        let mut r = RemoveLast::start(&mut doc, mailbox.open(0)).unwrap();
        let step = r.on_object_pick(Handle::new(moved.entities[0]), pt(0.0, 0.0));
        let shorter = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert_eq!(shorter.clicks.len(), 2);
        assert_eq!(shorter.initial_units, first.initial_units);
        assert_eq!(first_frame(&shorter), frame);
    }

    #[test]
    fn changing_the_vehicle_of_a_branched_trajectory_drops_the_units() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = branched(&mut doc);
        let other = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id != first.vehicle.id)
            .unwrap();
        let mailbox = Mailbox::default();
        let mut c = ChangeVehicle::start(&mut doc, other, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        let redone = finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert!(redone.initial_units.is_empty());
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);

        // Una trayectoria que ya partía alineada tampoco.
        let plain = drawn(&mut doc, trajectory("", &[(20.0, 0.0), (40.0, 4.0)]));
        let again = steerline_engine::library::builtin().remove(1);
        let mut c = ChangeVehicle::start(&mut doc, again, mailbox.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(plain.entities[0]), pt(0.0, 0.0));
        finish(step, &mailbox, &mut doc).unwrap().unwrap();
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn changing_only_the_bogie_angle_preserves_a_branched_rigs_pose() {
        let mut first = trajectory("", &[(10.0, 0.0), (40.0, 25.0)]);
        first.vehicle = vehicle_named("aashto-wb-19");
        first.vehicle.units[1].rear_steering = Some(RearSteering::Manual {
            max_angle: 0.4,
            angle: 0.0,
        });
        let path = solve_path(&first.vehicle, first.start, &first.steps());
        let mut next = trajectory("", &[]);
        next.vehicle = first.vehicle.clone();
        next.start = end_pose(first.start, &path.segments);
        next.initial_units = crate::geometry::end_units(&first);
        assert!((next.initial_units[0][2] - next.initial_units[1][2]).abs() > 1e-3);
        let (sin, cos) = next.start.heading.sin_cos();
        next.clicks.push(Click {
            x: next.start.x + 20.0 * cos,
            y: next.start.y + 20.0 * sin,
        });
        let mut new_setting = next.vehicle.clone();
        new_setting.units[1].set_manual_rear_steer(-0.2).unwrap();
        let Change::Redo { after, .. } = redo_with(&new_setting, next.clone(), false).unwrap()
        else {
            panic!("expected redrawn trajectory");
        };
        assert_eq!(after.initial_units, next.initial_units);
        assert_eq!(after.vehicle, new_setting);

        // Un equipo o una geometría diferente sí requieren realinear.
        new_setting.units[1].rear_steering = Some(RearSteering::Manual {
            max_angle: 0.5,
            angle: -0.2,
        });
        assert!(initial_units_with(&new_setting, &next).is_empty());
        new_setting.units[1].rear_steering = next.vehicle.units[1].rear_steering;
        new_setting.units[1].width += 0.1;
        assert!(initial_units_with(&new_setting, &next).is_empty());
    }

    #[test]
    fn uncoupling_a_branched_trajectory_keeps_its_start() {
        let mut doc = FakeDoc::with_insunits(6);
        // An articulated trajectory that ends turning, and a new one that
        // starts where it ended, with the units as it left them.
        let mut first = trajectory("", &[(10.0, 0.0), (40.0, 25.0)]);
        first.vehicle = vehicle_named("aashto-wb-19");
        let path = solve_path(&first.vehicle, first.start, &first.steps());
        let mut t = trajectory("", &[]);
        t.vehicle = first.vehicle.clone();
        t.start = end_pose(first.start, &path.segments);
        let (sin, cos) = t.start.heading.sin_cos();
        t.clicks = vec![Click {
            x: t.start.x + 20.0 * cos,
            y: t.start.y + 20.0 * sin,
        }];
        t.initial_units = crate::geometry::end_units(&first);
        assert_eq!(t.initial_units.len(), t.vehicle.units.len());
        assert!((t.initial_units[0][2] - t.initial_units[1][2]).abs() > 1e-3);
        let branched = drawn(&mut doc, t);

        let alone = uncouple_near(&mut doc, &branched, (branched.start.x, branched.start.y));
        assert_eq!(alone.uncoupled_at, Some(0));

        // El conjunto entero queda estacionado en el comienzo, como quedó.
        assert_eq!(alone.initial_units, branched.initial_units);
        let frame = first_frame(&alone);
        let poses = alone.initial_poses().unwrap();
        assert_eq!(frame.units.len(), 2);
        assert_eq!(frame.units.len(), poses.len());
        for (p, q) in frame.units.iter().zip(&poses) {
            assert!((p.axle.0 - q.axle.0).hypot(p.axle.1 - q.axle.1) < 1e-9);
            assert!((p.heading - q.heading).abs() < 1e-9);
        }
        assert_eq!(store::load(&doc, &alone.id).unwrap(), alone);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    /// Un clic de marcha atrás que ya no se alcanza (aquí, delante del eje
    /// trasero) se quita.
    #[test]
    fn a_reverse_click_no_longer_reached_is_dropped() {
        use steerline_engine::free::Reverse;
        let v = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "yutong-e12")
            .unwrap();
        let start = Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        };
        let back = Steering::Reverse(Reverse::Follow { radius: None });
        let steps = vec![
            (Click { x: 25.0, y: 0.0 }, Steering::Follow { radius: None }),
            (Click { x: 40.0, y: 0.0 }, back),
            (Click { x: 5.0, y: -3.0 }, back),
        ];
        let settled = settle(&v, start, &steps);
        assert_eq!(settled.dropped, vec![(1, steerline_engine::reverse::AHEAD)]);
        assert_eq!(settled.steps, vec![steps[0], steps[2]]);
    }

    // ---- 3D models (`STLN 3D`) with the other features ----

    /// The vertices of every 3D mesh that `doc` holds for `id`, in drawing
    /// units.
    fn meshes_of(doc: &FakeDoc, id: &str) -> Vec<Vec<[f64; 3]>> {
        doc.doc
            .entities()
            .filter(|e| store::id_of(e).as_deref() == Some(id))
            .filter_map(|e| match e {
                EntityType::PolyfaceMesh(m) => {
                    assert_eq!(m.common.layer, draw::LAYER_MODEL);
                    Some(
                        m.vertices
                            .iter()
                            .map(|v| [v.location.x, v.location.y, v.location.z])
                            .collect(),
                    )
                }
                _ => None,
            })
            .collect()
    }

    /// The poses a plan silhouette was drawn with: those of the units and,
    /// on a frame-steered machine, those of its two frames
    /// (`Frame::halves`).
    #[derive(Clone, Debug, PartialEq)]
    struct PlanPoses {
        units: Vec<UnitPose>,
        halves: Vec<UnitPose>,
    }

    /// The meshes of `t`'s 3D model at each set of poses of `poses`, in
    /// drawing units.
    fn meshes_at(t: &Trajectory, poses: &[PlanPoses]) -> Vec<Vec<[f64; 3]>> {
        let model = VehicleModel::new(&t.vehicle).expect("el vehículo tiene alturas");
        let scale = 1.0 / t.meters_per_unit;
        poses
            .iter()
            .flat_map(|p| {
                model
                    .at_halves(&p.units, &p.halves)
                    .map(|m| {
                        m.vertices
                            .iter()
                            .map(|&[x, y, z]| [x * scale, y * scale, z * scale])
                            .collect()
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// The plan silhouettes of the drawing of `t` with the style of `doc`,
    /// as (their poses, only an interval silhouette): those of the drawn
    /// trajectory, or of every simulated stretch if it has a simulation.
    fn plans_of(doc: &FakeDoc, t: &Trajectory) -> Vec<(PlanPoses, bool)> {
        let every = crate::style::for_drawing(doc).silhouettes_every;
        let poses = |p: &geometry::PositionedPlan| {
            let poses = PlanPoses {
                units: p.units.clone(),
                halves: p.halves.clone(),
            };
            (poses, p.interval)
        };
        match &t.simulation {
            Some(settings) => Simulation::with_silhouettes_every(t, settings, every)
                .unwrap()
                .stretches
                .iter()
                .flat_map(|s| s.plans.iter().map(poses))
                .collect(),
            None => Geometry::with_silhouettes_every(t, every)
                .plans
                .iter()
                .map(poses)
                .collect(),
        }
    }

    /// The poses that take a 3D model in the drawing of `t`: those of its
    /// plan silhouettes but the style's interval ones.
    fn plan_poses(doc: &FakeDoc, t: &Trajectory) -> Vec<PlanPoses> {
        plans_of(doc, t)
            .into_iter()
            .filter(|(_, interval)| !interval)
            .map(|(poses, _)| poses)
            .collect()
    }

    /// The 3D models of `t` are those of its vehicle at `poses`, one set per
    /// pose and no other; without a simulation the plan silhouettes on
    /// `STEERLINE-VEHICULO` are those of `plans_of`.
    fn assert_models_at(doc: &FakeDoc, t: &Trajectory, poses: &[PlanPoses]) {
        let mut found = meshes_of(doc, &t.id);
        let want = meshes_at(t, poses);
        assert_eq!(found.len(), want.len());
        for mesh in &want {
            let i = found
                .iter()
                .position(|m| m == mesh)
                .unwrap_or_else(|| panic!("falta la malla en {:?}", mesh[0]));
            found.swap_remove(i);
        }
        if t.simulation.is_none() {
            let lines = |v: &Vehicle| steerline_engine::plan_view::PlanView::aligned(v).len();
            let whole = lines(&t.vehicle);
            // Desenganchada, las plantas con una sola unidad son las del
            // tractor solo, con sus propias líneas.
            let tractor = t.vehicle.without_trailers().map_or(whole, |v| lines(&v));
            let want: usize = plans_of(doc, t)
                .iter()
                .map(|(p, _)| {
                    if p.units.len() == t.vehicle.units.len() {
                        whole
                    } else {
                        tractor
                    }
                })
                .sum();
            let silhouettes = doc
                .doc
                .entities()
                .filter(|e| {
                    store::id_of(e).as_deref() == Some(t.id.as_str())
                        && e.common().layer == draw::LAYER_VEHICLE
                })
                .count();
            assert_eq!(silhouettes, want);
        }
    }

    /// Turns the 3D models of `t` on, in one undo step.
    fn with_models(doc: &mut FakeDoc, t: Trajectory) -> Trajectory {
        let groups = doc.undo_groups.len();
        let on = apply(doc, Change::ToggleModel(t)).unwrap().unwrap();
        assert!(on.model_3d);
        one_more_steerline_step(doc, groups);
        on
    }

    /// The front axle centre of a pose of `vehicle`.
    fn front_of(vehicle: &Vehicle, units: &[UnitPose]) -> (f64, f64) {
        let (x, y) = units[0].axle;
        let l = vehicle.wheelbase();
        (
            x + l * units[0].heading.cos(),
            y + l * units[0].heading.sin(),
        )
    }

    #[test]
    fn models_3d_follow_a_reverse_leg_and_stand_at_its_cusp() {
        use steerline_engine::free::Reverse;
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory("", &[]);
        let l = t.vehicle.wheelbase();
        let back_to = 30.0 - l - 12.0;
        t.set_steps(vec![
            (Click { x: 30.0, y: 0.0 }, Steering::Arc),
            (
                Click { x: back_to, y: 0.0 },
                Steering::Reverse(Reverse::Straight),
            ),
        ]);
        let first = drawn(&mut doc, t);
        assert!(first.has_reverse());
        let on = with_models(&mut doc, first);
        let poses = plan_poses(&doc, &on);
        assert_models_at(&doc, &on, &poses);
        // The start, the cusp at the end of the forward click and the end of
        // the reverse click, which is a reverse frame.
        let g = Geometry::of(&on);
        assert_eq!(poses.len(), 3, "{:?}", g.frame_s());
        let (x, y) = front_of(&on.vehicle, &poses[1].units);
        assert!((x - 30.0).hypot(y) < 1e-3, "cúspide en ({x}; {y})");
        let last = g.frames.last().unwrap();
        assert!(last.reverse);
        assert_eq!(poses[2].units, last.units);
        let (x, y) = poses[2].units[0].axle;
        assert!((x - back_to).hypot(y) < 1e-3, "eje trasero en ({x}; {y})");
    }

    #[test]
    fn models_3d_of_a_dragged_click_stand_at_the_click_not_along_its_trail() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory("", &[(30.0, 9.0)]);
        t.steering = vec![Steering::Pursuit { radius: None }];
        t.trails = vec![(1..=25)
            .map(|k| {
                let x = f64::from(k);
                Click {
                    x,
                    y: 0.012 * x * x,
                }
            })
            .collect()];
        let first = drawn(&mut doc, t);
        assert_eq!(first.trail(0).len(), 25);
        let on = with_models(&mut doc, first);
        let poses = plan_poses(&doc, &on);
        assert_models_at(&doc, &on, &poses);
        // One set at the start and one at the user click: none at the 25
        // trail points.
        assert_eq!(poses.len(), 2);
        let (x, y) = front_of(&on.vehicle, &poses[1].units);
        assert!((x - 30.0).hypot(y - 9.0) < 1e-3, "({x}; {y})");
        // The legacy drag (Follow steps): only at the user clicks too.
        let mut doc = FakeDoc::with_insunits(6);
        let old = drawn(&mut doc, dragged());
        let on = with_models(&mut doc, old);
        let poses = plan_poses(&doc, &on);
        assert_eq!(poses.len(), 1 + on.node_ends().len());
        assert_models_at(&doc, &on, &poses);
    }

    #[test]
    fn models_3d_of_a_branched_trajectory_start_with_its_units_turned() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = branched(&mut doc);
        let on = with_models(&mut doc, t);
        let poses = plan_poses(&doc, &on);
        assert_models_at(&doc, &on, &poses);
        let start = on.initial_poses().unwrap();
        assert_eq!(poses[0].units, start);
        assert!((start[0].heading - 0.3).abs() < 1e-12);
    }

    #[test]
    fn models_3d_of_an_uncoupled_path_park_the_trailer_once() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory("", &[(20.0, 0.0), (40.0, 4.0)]);
        t.vehicle = vehicle_named("aashto-wb-19");
        t.uncoupled_at = Some(0);
        let first = drawn(&mut doc, t);
        let on = with_models(&mut doc, first);
        let poses = plan_poses(&doc, &on);
        assert!(poses.len() > 1);
        assert_eq!(poses.iter().filter(|p| p.units.len() == 2).count(), 1);
        assert_models_at(&doc, &on, &poses);
    }

    /// A trajectory of an uncoupled vehicle saved before the heights existed
    /// takes the height of its catalogue model's lead unit.
    #[test]
    fn an_old_uncoupled_trajectory_takes_the_lead_unit_height_of_its_catalogue_model() {
        let mut doc = FakeDoc::with_insunits(6);
        let full = vehicle_named("aashto-wb-19");
        let mut t = trajectory("", &[(20.0, 0.0)]);
        t.vehicle = full.without_trailers().unwrap();
        t.vehicle.units[0].height = None;
        let old = drawn(&mut doc, t);
        let on = with_models(&mut doc, old);
        assert!(full.units[0].height.is_some());
        assert_eq!(on.vehicle.units[0].height, full.units[0].height);
        let poses = plan_poses(&doc, &on);
        assert_models_at(&doc, &on, &poses);
    }

    #[test]
    fn models_3d_of_a_simulation_follow_every_stretch_after_a_missed_click() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, parking());
        let settings = FreeSteer::default();
        let before = simulated(&mut doc, &first, settings);
        let sim = Simulation::of(&before, &settings).unwrap();
        assert!(sim.stretches.len() > 1, "sin tramos que vuelvan a partir");
        let on = with_models(&mut doc, before);
        assert_eq!(on.simulation, Some(settings));
        let poses = plan_poses(&doc, &on);
        assert_models_at(&doc, &on, &poses);
        // Each stretch that starts again has its own set where it starts, as
        // the drawing leaves the vehicle there.
        for stretch in sim.stretches.iter().skip(1) {
            assert_eq!(stretch.plans[0].s, 0.0);
            assert!(poses.iter().any(|p| p.units == stretch.plans[0].units));
        }
    }

    /// The outline points of the plan silhouettes of `t` that take a 3D
    /// model (those of `plan_poses`), in drawing units.
    fn plan_body_points(doc: &FakeDoc, t: &Trajectory) -> Vec<(f64, f64)> {
        use steerline_engine::plan_view::Role;
        let every = crate::style::for_drawing(doc).silhouettes_every;
        let plans: Vec<geometry::PositionedPlan> = match &t.simulation {
            Some(settings) => Simulation::with_silhouettes_every(t, settings, every)
                .unwrap()
                .stretches
                .into_iter()
                .flat_map(|s| s.plans)
                .collect(),
            None => Geometry::with_silhouettes_every(t, every).plans,
        };
        let scale = 1.0 / t.meters_per_unit;
        plans
            .iter()
            .filter(|p| !p.interval)
            .flat_map(|p| &p.paths)
            .filter(|p| p.role == Role::Body)
            .flat_map(|p| &p.points)
            .map(|&(x, y)| (x * scale, y * scale))
            .collect()
    }

    /// The 3D models of a frame-steered machine bend at the joint like its
    /// plan silhouettes, drawn and simulated: every outline point of every
    /// silhouette that takes a model, on the front frame or on the rear one,
    /// has a mesh vertex on it.
    #[test]
    fn models_3d_of_a_frame_steered_machine_bend_at_the_joint_like_its_plan() {
        let bend_like_the_plan = |doc: &FakeDoc, t: &Trajectory| {
            let poses = plan_poses(doc, t);
            assert_models_at(doc, t, &poses);
            let bent = poses
                .iter()
                .filter(|p| match p.halves[..] {
                    [front, rear] => (front.heading - rear.heading).abs() > 0.2,
                    _ => false,
                })
                .count();
            assert!(bent >= 1, "{poses:?}");
            let found: Vec<[f64; 3]> = meshes_of(doc, &t.id).into_iter().flatten().collect();
            for (x, y) in plan_body_points(doc, t) {
                assert!(
                    found.iter().any(|p| (p[0] - x).hypot(p[1] - y) < 1e-6),
                    "planta ({x}; {y})"
                );
            }
        };
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory("", &[(8.0, 4.0), (6.0, 14.0)]);
        t.vehicle = vehicle_named("ficha-cargador-cat-950gc");
        let first = drawn(&mut doc, t);
        let on = with_models(&mut doc, first);
        bend_like_the_plan(&doc, &on);
        let settings = FreeSteer::default();
        let after = simulated(&mut doc, &on, settings);
        assert_eq!(after.simulation, Some(settings));
        assert!(after.model_3d);
        bend_like_the_plan(&doc, &after);
    }

    #[test]
    fn models_3d_of_a_template_and_a_corner_keep_their_labels() {
        for template in [a_template(), a_corner()] {
            let mut doc = FakeDoc::with_insunits(6);
            let t = drawn_template(&mut doc, vehicle_named("yutong-e12"), template);
            let labels = template_parts(&doc, &t.id).0;
            assert!(labels > 0);
            let on = with_models(&mut doc, t);
            assert_eq!(on.template, Some(template));
            assert_eq!(template_parts(&doc, &on.id).0, labels);
            let poses = plan_poses(&doc, &on);
            assert_models_at(&doc, &on, &poses);
        }
    }

    /// The 3D models skip the style's interval silhouettes, which would make
    /// a long trajectory heavy, and take no pen: they keep their own colours
    /// on their own layer.
    #[test]
    fn models_3d_skip_the_interval_silhouettes_of_the_style_and_take_no_pen() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, trajectory("", &[(45.0, 0.0)]));
        let on = with_models(&mut doc, first);
        let style = crate::style::Style {
            silhouettes_every: 10.0,
            silhouettes: crate::style::Pen {
                color: Some(6),
                linetype: Some("Continuous".into()),
                ..crate::style::Pen::default()
            },
            ..crate::style::Style::default()
        };
        apply(
            &mut doc,
            Change::Settings {
                units: None,
                standard: None,
                style: Some(style),
            },
        )
        .unwrap();
        let t = store::load(&doc, &on.id).unwrap();
        assert!(t.model_3d);
        // Plans at the start, 10, 20, 30 and 40 m, and the click at 45 m;
        // models only at the start and the click.
        assert_eq!(plans_of(&doc, &t).len(), 6);
        let poses = plan_poses(&doc, &t);
        assert_eq!(poses.len(), 2);
        assert_models_at(&doc, &t, &poses);
        let model = VehicleModel::new(&t.vehicle).unwrap();
        let colours: Vec<_> = model
            .at(&poses[0].units)
            .map(|m| codec::types::Color::from_rgb(m.rgb[0], m.rgb[1], m.rgb[2]))
            .collect();
        let mut meshes = 0;
        for e in doc.doc.entities() {
            if let EntityType::PolyfaceMesh(m) = e {
                assert!(colours.contains(&m.common.color), "{:?}", m.common.color);
                assert_ne!(m.common.linetype, "Continuous");
                meshes += 1;
            }
        }
        assert!(meshes > 0);
    }

    /// A straight 2 km trajectory of `id` with a click every 20 m: 101
    /// poses that could take a 3D model.
    fn two_kilometres(id: &str) -> Trajectory {
        let clicks: Vec<(f64, f64)> = (1..=100).map(|k| (20.0 * f64::from(k), 0.0)).collect();
        let mut t = trajectory("", &clicks);
        t.vehicle = vehicle_named(id);
        t
    }

    #[test]
    fn a_long_trajectory_draws_a_bounded_number_of_3d_models() {
        for id in ["aashto-wb-19", "redevu-bus-articulado-clase-c"] {
            let mut doc = FakeDoc::with_insunits(6);
            let first = drawn(&mut doc, two_kilometres(id));
            let on = with_models(&mut doc, first);
            let all = plan_poses(&doc, &on);
            assert_eq!(all.len(), 101, "{id}");
            let per_pose = VehicleModel::new(&on.vehicle).unwrap().meshes_per_pose();
            let fit = draw::MAX_MODEL_MESHES / per_pose;
            let found = meshes_of(&doc, &on.id);
            assert_eq!(found.len(), fit * per_pose, "{id}");
            assert!(found.len() <= draw::MAX_MODEL_MESHES, "{id}");
            // The first and the last poses are among them.
            for end in [&all[0], &all[100]] {
                for mesh in meshes_at(&on, std::slice::from_ref(end)) {
                    assert!(found.contains(&mesh), "{id}");
                }
            }
        }
    }

    #[test]
    #[ignore = "tiempo: correr en release con --ignored"]
    fn a_long_trajectory_with_3d_models_draws_fast() {
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, two_kilometres("aashto-wb-19"));
        let start = std::time::Instant::now();
        let on = with_models(&mut doc, first);
        let took = start.elapsed();
        eprintln!("2 km con modelos 3D: {took:?}");
        assert!(meshes_of(&doc, &on.id).len() <= draw::MAX_MODEL_MESHES);
        assert!(took < std::time::Duration::from_secs(1), "{took:?}");
    }

    /// Al llevar el clic de marcha atrás de una grúa horquilla, que dirige
    /// solo su eje trasero, a un punto que no se alcanza tras un giro que
    /// deja sus ruedas giradas, la línea roja sale de su eje trasero real:
    /// donde empieza el recorrido dibujado de su marcha atrás, junto al eje
    /// trasero de la simulación.
    #[test]
    fn a_rear_steered_reverse_click_moved_out_of_reach_is_marked_from_its_rear_axle() {
        use steerline_engine::free::Reverse;
        let mut t = trajectory("", &[]);
        t.vehicle = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "ficha-horquilla-linde-h25d")
            .unwrap();
        let forward = vec![
            (
                Click { x: 10.0, y: 0.0 },
                Steering::FixedArc { radius: None },
            ),
            (
                Click { x: 13.0, y: 3.0 },
                Steering::FixedArc { radius: None },
            ),
        ];
        let path = solve_path(&t.vehicle, t.start, &forward);
        let frames = steerline_engine::kinematics::simulate(&t.vehicle, &path, 0.01);
        let last = frames.last().unwrap();
        assert!(last.steer.abs() > 0.5, "{}", last.steer);
        let rear = last.units[0].axle;
        let (s, c) = (last.units[0].heading - last.steer + std::f64::consts::PI).sin_cos();
        let back = Click {
            x: rear.0 + 3.0 * c - 4.0 * s,
            y: rear.1 + 3.0 * s + 4.0 * c,
        };
        let mut steps = forward;
        steps.push((back, Steering::Reverse(Reverse::Follow { radius: None })));
        t.set_steps(steps);
        let mut doc = FakeDoc::with_insunits(6);
        let first = drawn(&mut doc, t);
        assert_eq!(first.clicks.len(), 3);
        // El recorrido dibujado del eje trasero en la marcha atrás: la
        // polilínea abierta que no parte del origen.
        let starts: Vec<(f64, f64)> = first
            .entities
            .iter()
            .filter_map(|&h| match doc.doc.get_entity(Handle::new(h)) {
                Some(EntityType::LwPolyline(p)) if p.common.layer == LAYER_PATH && !p.is_closed => {
                    p.vertices.first().map(|v| (v.location.x, v.location.y))
                }
                _ => None,
            })
            .collect();
        assert_eq!(starts.len(), 2, "{starts:?}");
        let line = *starts.iter().find(|p| p.0.hypot(p.1) > 1.0).unwrap();
        assert!(
            (line.0 - rear.0).hypot(line.1 - rear.1) < 0.01,
            "{line:?} / {rear:?}"
        );
        let mailbox = Mailbox::default();
        let mut e = EditNodes::start(&mut doc, mailbox.open(0)).unwrap();
        e.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        e.on_point(pt(back.x, back.y));
        let ahead = pt(rear.0 - 4.0 * c, rear.1 - 4.0 * s);
        let red: Vec<Vec<[f64; 3]>> = e
            .on_cursor_move(ahead)
            .into_iter()
            .filter_map(|w| match w {
                PreviewWire::Polyline { points, color } if color == Some(WARNING_COLOR) => {
                    Some(points)
                }
                _ => None,
            })
            .collect();
        assert_eq!(red.len(), 1, "{red:?}");
        let from = red[0][0];
        assert!(
            (from[0] - line.0).hypot(from[1] - line.1) < 1e-6,
            "{from:?} / {line:?}"
        );
        assert_eq!(red[0][1], ahead);
    }
}
