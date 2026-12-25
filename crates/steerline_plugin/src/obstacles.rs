//! Lo que hay en el dibujo y el vehículo no puede tocar: las líneas de las capas
//! elegidas, donde se ven en el espacio modelo.
//!
//! Se recorren los objetos del espacio modelo y, por cada inserción, los de su
//! bloque: también los de una referencia externa, que OCS carga como un bloque
//! más. Las reglas son las de OCS 2026.52 al dibujar: qué capas y qué escalas de
//! anotación se ven, en qué capa se ve lo que está en la 0 de un bloque, dónde queda
//! cada copia y qué esconde un recorte. Revisarlas con cada OCS.
//!
//! Lo que no se puede leer se cuenta, y lo que falta se nombra: callarlo sería dar
//! por libre un paso que no lo está.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use codec::classes::civil::CivilKind;
use codec::entities::{EntityCommon, ExtendedEntityData, Insert};
use codec::objects::{ObjectContextData, ObjectContextKind, ObjectType, SpatialFilter};
use codec::tables::{normalize_name, BlockRecord};
use codec::types::{Matrix3, Matrix4, Transform, Vector3};
use codec::xdata::{ExtendedData, XDataValue};
use codec::{CadDocument, EntityType, Handle};

use crate::curves::{self, to_side, Fine, Place, Ring, Stroke, EVERYWHERE};
use crate::draw::XDATA_APP;

/// La flecha (m) con que se parte una curva.
const SAGITTA: f64 = 0.0005;
/// Hasta qué radio (m) un círculo es un poste. En uno mayor cabe una rueda entera:
/// el vehículo puede estar dentro sin tocarlo, y el círculo es su línea.
const POST: f64 = 0.3;
/// Las copias de una inserción en matriz que dibuja OCS a lo más: de una mayor,
/// dibuja una sola.
const COPIES: usize = 20_000;
/// Cuántos bloques, uno dentro de otro, dibuja OCS a lo más.
const DEEPEST: usize = 32;

pub use steerline_engine::clearance::{Obstacle, Point};

/// Lo que hay que comparar, en metros y en coordenadas del dibujo.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Read {
    pub lines: Vec<Obstacle>,
    /// Objetos visibles de esas capas que no se pueden comparar, y los que OCS no
    /// dibuja como dice el archivo.
    pub unread: usize,
    /// Las capas elegidas en que no hay nada que comparar: porque ya no están, se
    /// vaciaron, se apagaron, se congelaron o las esconde un recorte. Las de `unloaded` no
    /// se repiten aquí.
    pub missing: Vec<String>,
    /// Las referencias externas a la vista que no están cargadas y podrían traer algo de
    /// esas capas.
    pub unloaded: Vec<String>,
}

/// Las capas del espacio modelo con alguna línea legible y visible, en orden
/// alfabético.
pub fn layers(doc: &CadDocument) -> Vec<String> {
    let mut offered = Offered::default();
    Walk::new(doc, 1.0).model(&mut offered);
    let mut names: Vec<String> = offered.layers.iter().map(|l| layer_name(doc, l)).collect();
    // Las que empiezan con un asterisco son del sistema: OCS tampoco las ofrece.
    names.retain(|name| !own_name(name).starts_with('*'));
    names.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()).then(a.cmp(b)));
    names.dedup();
    names
}

/// Las líneas de las capas `layers` que tocan `zone` ([x mínimo, y mínimo, x máximo,
/// y máximo], en metros).
pub fn read(doc: &CadDocument, layers: &[String], meters_per_unit: f64, zone: [f64; 4]) -> Read {
    let mut chosen = Chosen::new(layers, zone);
    Walk::new(doc, meters_per_unit).model(&mut chosen);
    let is_missing = |(k, layer): &(usize, &String)| {
        let known = chosen.absent.iter().any(|name| belongs(layer, name));
        chosen.names[&normalize_name(layer)] == *k && !chosen.found[*k] && !known
    };
    let missing = layers.iter().enumerate().filter(is_missing);
    Read {
        missing: missing.map(|(_, layer)| layer.clone()).collect(),
        unloaded: chosen.absent.iter().map(|name| name.to_string()).collect(),
        lines: chosen.lines,
        unread: chosen.unread.len(),
    }
}

/// La capa de lo que se tocó en `point` (unidades del dibujo), también dentro de un
/// bloque o de una referencia externa: ahí, la de la línea más cercana. `None` si
/// es de Steerline o no hay ninguna línea.
pub fn layer_at(doc: &CadDocument, handle: Handle, point: Point) -> Option<String> {
    let entity = doc.get_entity(handle)?;
    let mut walk = Walk::new(doc, 1.0);
    let on = walk.sight.shown(entity, None)?;
    if !matches!(entity, EntityType::Insert(_)) {
        return Some(layer_name(doc, on.layer));
    }
    let mut touched = Touched {
        point: [point.0, point.1],
        nearest: f64::INFINITY,
        layer: None,
    };
    walk.entity(entity, None, &Transform::identity(), &mut touched);
    touched.layer.map(|layer| layer_name(doc, layer))
}

/// La capa `layer`, con el nombre que tiene en el dibujo.
fn layer_name(doc: &CadDocument, layer: &str) -> String {
    let known = doc.layers.get(layer);
    known.map_or(layer, |l| l.name.as_str()).to_string()
}

/// El nombre de una capa en su propio dibujo: sin el de la referencia que la trae.
fn own_name(layer: &str) -> &str {
    layer.rsplit_once('|').map_or(layer, |(_, own)| own)
}

/// Si la capa `layer` es de la referencia `reference`.
fn belongs(layer: &str, reference: &str) -> bool {
    let layer = normalize_name(layer);
    let rest = layer.strip_prefix(&normalize_name(reference));
    rest.is_some_and(|rest| rest.starts_with('|'))
}

/// En qué capa se ve algo, y si está apagada: lo que está en la 0 de un bloque se
/// ve en la de su inserción.
#[derive(Debug, Clone, Copy)]
struct On<'a> {
    layer: &'a str,
    off: bool,
}

/// Un bloque, según la capa en que está puesto.
type Placed<'a> = (*const BlockRecord, &'a str, bool);

fn placed_on<'a>(record: &'a BlockRecord, on: On<'a>) -> Placed<'a> {
    (std::ptr::from_ref(record), on.layer, on.off)
}

/// Lo que hace cada lectura con lo que se ve en el dibujo.
trait Reader<'a> {
    /// Si hace falta entrar en el bloque `record`, puesto en `on`. `clipped`: si lo
    /// corta algún recorte.
    fn enters(
        &mut self,
        sight: &mut Sight<'a>,
        record: &'a BlockRecord,
        on: On<'a>,
        clipped: bool,
    ) -> bool;

    /// Un objeto a la vista en la capa `layer`, en su lugar `place` y dentro de los
    /// recortes `clips`.
    fn object(
        &mut self,
        doc: &'a CadDocument,
        entity: &'a EntityType,
        layer: &'a str,
        place: &Place,
        clips: &[Ring],
    );

    /// Una inserción a la vista de la que no hay nada que leer: la de la referencia
    /// `name`, puesta en `on` y sin cargar, o la de un bloque que el dibujo no define, si
    /// no hay `on`.
    fn absent(&mut self, _name: &'a str, _on: Option<On<'a>>) {}

    /// Una inserción que OCS no dibuja como dice el archivo.
    fn misdrawn(&mut self, _insert: Handle) {}
}

/// Qué se ve del dibujo.
struct Sight<'a> {
    doc: &'a CadDocument,
    /// Si cada capa está apagada, y si está congelada.
    layers: HashMap<&'a str, [bool; 2]>,
    /// Si se ve lo anotativo de cualquier escala, y no solo lo que tiene la del dibujo.
    all_scales: bool,
}

impl<'a> Sight<'a> {
    /// En qué capa se ve `entity`, o `None` si no se ve. `inside` es la de la
    /// inserción del bloque en que está.
    fn shown(&mut self, entity: &'a EntityType, inside: Option<On<'a>>) -> Option<On<'a>> {
        let common = entity.common();
        // La geometría de construcción de un bloque solo se ve al editarlo, y un
        // sombreado, con el relleno encendido.
        let marked = |app: &str| common.extended_data.get_record(app).is_some();
        let unfilled = matches!(entity, EntityType::Hatch(_)) && !self.doc.header.fill_mode;
        if common.invisible || unfilled || marked(XDATA_APP) || marked("OCS_BLOCK_CONSTRUCTION") {
            return None;
        }
        let layer = common.layer.as_str();
        let on = match inside {
            Some(on) if own_name(layer) == "0" => on,
            _ => {
                let doc = self.doc;
                let [off, frozen] = *self.layers.entry(layer).or_insert_with(|| {
                    let known = doc.layers.get(layer);
                    known.map_or([false; 2], |l| [l.is_off(), l.is_frozen()])
                });
                if frozen {
                    return None;
                }
                On { layer, off }
            }
        };
        if !self.all_scales && is_off_scale(self.doc, entity, inside.is_none()) {
            return None;
        }
        // Una inserción en una capa apagada muestra lo que su bloque tenga en otras.
        (!on.off || matches!(entity, EntityType::Insert(_))).then_some(on)
    }
}

/// Los objetos del bloque `record`.
fn members<'a>(
    doc: &'a CadDocument,
    record: &'a BlockRecord,
) -> impl Iterator<Item = &'a EntityType> {
    let own = record
        .entity_handles
        .iter()
        .filter_map(|h| doc.get_entity(*h));
    own.filter(|e| !matches!(e, EntityType::Block(_) | EntityType::BlockEnd(_)))
}

/// Si `record` es una referencia externa sin cargar: no trae nada. Una que está
/// dentro de otra ya no se marca como referencia, pero conserva su archivo.
fn is_absent(doc: &CadDocument, record: &BlockRecord) -> bool {
    let flags = &record.flags;
    (flags.is_xref || flags.is_xref_overlay || !record.xref_path.is_empty())
        && members(doc, record).next().is_none()
}

/// El recorrido por lo que se ve en el espacio modelo.
struct Walk<'a> {
    sight: Sight<'a>,
    meters_per_unit: f64,
    /// Los bloques en que se está, uno dentro de otro.
    inside: Vec<&'a BlockRecord>,
    /// Los recortes de las inserciones en que se está.
    clips: Vec<Ring>,
    /// Lo que crece un bloque anotativo, cuando ya hizo falta (`annotation`).
    annotation: Option<f64>,
}

impl<'a> Walk<'a> {
    fn new(doc: &'a CadDocument, meters_per_unit: f64) -> Walk<'a> {
        Walk {
            sight: Sight {
                doc,
                layers: HashMap::new(),
                all_scales: doc.drawing_variable("ANNOALLVISIBLE").map(str::trim) != Some("0"),
            },
            meters_per_unit,
            inside: Vec::new(),
            clips: Vec::new(),
            annotation: None,
        }
    }

    fn model(&mut self, reader: &mut dyn Reader<'a>) {
        let doc = self.sight.doc;
        if let Some(record) = doc.block_records.get("*Model_Space") {
            for entity in members(doc, record) {
                self.entity(entity, None, &Transform::identity(), reader);
            }
        }
    }

    /// Un objeto del espacio modelo, o del bloque de una inserción que se ve en
    /// `inside`; `to_world` lleva sus coordenadas a las del dibujo.
    fn entity(
        &mut self,
        entity: &'a EntityType,
        inside: Option<On<'a>>,
        to_world: &Transform,
        reader: &mut dyn Reader<'a>,
    ) {
        let Some(on) = self.sight.shown(entity, inside) else {
            return;
        };
        if let EntityType::Insert(insert) = entity {
            return self.insert(insert, on, to_world, reader);
        }
        let place = Place::new(to_world, self.meters_per_unit);
        reader.object(self.sight.doc, entity, on.layer, &place, &self.clips);
    }

    fn insert(
        &mut self,
        insert: &'a Insert,
        on: On<'a>,
        to_world: &Transform,
        reader: &mut dyn Reader<'a>,
    ) {
        let doc = self.sight.doc;
        let Some(record) = doc.block_records.get(&insert.block_name) else {
            return reader.absent(&insert.block_name, None);
        };
        if is_absent(doc, record) {
            return reader.absent(&record.name, Some(on));
        }
        // OCS tampoco dibuja un bloque dentro de sí mismo.
        let again = self.inside.iter().any(|open| std::ptr::eq(*open, record));
        let clip = clip_of(doc, insert);
        let clipped = clip.is_some() || !self.clips.is_empty();
        if again
            || self.inside.len() >= DEEPEST
            || !reader.enters(&mut self.sight, record, on, clipped)
        {
            return;
        }
        let cells = cells(insert);
        // Dentro de un bloque, OCS le aplica la escala de una matriz también a su
        // separación, y aplana un recorte si el bloque está inclinado.
        let is_scaled = (insert.x_scale(), insert.y_scale()) != (1.0, 1.0);
        let up = to_world.apply_rotation(Vector3::UNIT_Z);
        let is_tilted = up.x.hypot(up.y) > 1e-9 * up.length();
        let is_nested = !self.inside.is_empty();
        if cells.len() < insert.instance_count()
            || (is_nested && cells.len() > 1 && is_scaled)
            || (clip.is_some() && is_tilted)
        {
            reader.misdrawn(insert.common.handle);
        }
        let to_model = Transform::from_translation(-base_point(doc, record))
            .then(&self.at_scale(insert).get_transform());
        self.inside.push(record);
        for cell in cells {
            let to_world = to_model
                .then(&Transform::from_translation(cell))
                .then(to_world);
            let ring = clip.and_then(|clip| Ring::of(clip, &to_world, self.meters_per_unit));
            let open = self.clips.len();
            self.clips.extend(ring);
            for entity in members(doc, record) {
                self.entity(entity, Some(on), &to_world, reader);
            }
            self.clips.truncate(open);
        }
        self.inside.pop();
    }

    /// `insert` como se ve en la escala de anotación del dibujo: un bloque anotativo
    /// cambia con ella.
    fn at_scale(&mut self, insert: &'a Insert) -> Cow<'a, Insert> {
        let doc = self.sight.doc;
        let mut seen = Cow::Borrowed(insert);
        if let Some(ObjectContextKind::BlkRef {
            rotation,
            insertion,
            scale_factor: size,
        }) = representation(doc, insert)
        {
            let seen = seen.to_mut();
            (seen.rotation, seen.insert_point) = (*rotation, *insertion);
            seen.set_scale_unchecked(size.x, size.y, size.z);
        }
        let marks = &insert.common.extended_data;
        if marks.get_record("AcAnnotativeData").is_some() {
            let k = *self.annotation.get_or_insert_with(|| annotation(doc));
            let (x, y, z) = (seen.x_scale(), seen.y_scale(), seen.z_scale());
            seen.to_mut().set_scale_unchecked(x * k, y * k, z * k);
        }
        seen
    }
}

/// El punto de base de un bloque.
fn base_point(doc: &CadDocument, record: &BlockRecord) -> Vector3 {
    match doc.get_entity(record.block_entity_handle) {
        Some(EntityType::Block(block)) => block.base_point,
        _ => record.base_point,
    }
}

/// Cuánto se corre cada copia de `insert`, si es una matriz: por sus filas y
/// columnas, giradas con ella y sin su escala. Una sola si no lo es, o si tiene más
/// de las que dibuja OCS.
fn cells(insert: &Insert) -> Vec<Vector3> {
    let (columns, rows) = (insert.column_count.max(1), insert.row_count.max(1));
    if !insert.is_minsert() || insert.instance_count() > COPIES {
        return vec![Vector3::ZERO];
    }
    let turn = Matrix3::arbitrary_axis(insert.normal) * Matrix3::rotation_z(insert.rotation);
    let at = |column: u16, row: u16| {
        let x = f64::from(column) * insert.column_spacing;
        let y = f64::from(row) * insert.row_spacing;
        turn * Vector3::new(x, y, 0.0)
    };
    (0..rows)
        .flat_map(|row| (0..columns).map(move |column| (column, row)))
        .map(|(column, row)| at(column, row))
        .collect()
}

/// El valor de `key` en el diccionario `dictionary`.
fn entry(doc: &CadDocument, dictionary: Handle, key: &str) -> Option<Handle> {
    let entries = match doc.objects.get(&dictionary)? {
        ObjectType::Dictionary(d) => &d.entries,
        ObjectType::DictionaryWithDefault(d) => &d.entries,
        _ => return None,
    };
    let mut found = entries
        .iter()
        .filter(|(k, _)| k.trim().eq_ignore_ascii_case(key));
    found.next().map(|(_, value)| *value)
}

/// Las unidades del dibujo que mide una de papel en su escala de anotación.
fn annotation(doc: &CadDocument) -> f64 {
    let current = &doc.header.current_annotation_scale;
    let named = doc.objects.values().find_map(|object| match object {
        ObjectType::Scale(s) if !s.is_temporary && s.name.eq_ignore_ascii_case(current) => {
            Some(s.factor())
        }
        _ => None,
    });
    match named.unwrap_or(doc.header.annotation_scale_value) {
        paper if paper > 1e-9 => 1.0 / paper,
        _ => 1.0,
    }
}

/// Si un objeto es anotativo, cuando sus datos lo dicen.
fn says_annotative(data: &ExtendedData) -> Option<bool> {
    let mut values = data.get_record("AcadAnnotative")?.values.iter().rev();
    values.find_map(|value| match value {
        XDataValue::Integer16(on) => Some(*on != 0),
        _ => None,
    })
}

/// Si el bloque de `insert` es anotativo, cuando su definición lo dice.
fn is_block_annotative(doc: &CadDocument, insert: &Insert) -> Option<bool> {
    let record = doc.block_records.get(&insert.block_name)?;
    let own = doc.object_xdata(record.handle).and_then(says_annotative);
    own.or_else(|| {
        let begin = doc.get_entity(record.block_entity_handle)?;
        says_annotative(&begin.common().extended_data)
    })
}

/// Lo que un objeto guarda de cómo se ve en cada escala de anotación.
fn representations<'a>(doc: &'a CadDocument, common: &EntityCommon) -> Vec<&'a ObjectContextData> {
    let own = common.xdictionary_handle;
    let contexts = own.and_then(|own| entry(doc, own, "AcDbContextDataManager"));
    let scales = contexts.and_then(|all| entry(doc, all, "ACDB_ANNOTATIONSCALES"));
    let scales = scales.and_then(|scales| doc.objects.get(&scales));
    let Some(ObjectType::Dictionary(scales)) = scales else {
        return Vec::new();
    };
    let leaves = scales.entries.iter().map(|(_, h)| doc.objects.get(h));
    let leaves = leaves.filter_map(|leaf| match leaf {
        Some(ObjectType::ObjectContextData(leaf)) => Some(leaf.as_ref()),
        _ => None,
    });
    leaves.collect()
}

/// Si `leaf` es de la escala de anotación del dibujo.
fn is_current(doc: &CadDocument, leaf: &ObjectContextData) -> bool {
    let current = &doc.header.current_annotation_scale;
    match doc.objects.get(&leaf.scale) {
        Some(ObjectType::Scale(scale)) => scale.name.eq_ignore_ascii_case(current),
        _ => false,
    }
}

/// Si `entity` es anotativa y no tiene la escala de anotación del dibujo. Si dejó de
/// ser anotativa, las que guarda ya no valen; una inserción que no guarda nada no tiene
/// ninguna, y en el espacio modelo (`in_model`) no se ve.
fn is_off_scale(doc: &CadDocument, entity: &EntityType, in_model: bool) -> bool {
    let common = entity.common();
    let own = says_annotative(&common.extended_data);
    let block = match entity {
        EntityType::Insert(insert) => is_block_annotative(doc, insert),
        _ => None,
    };
    if common.xdictionary_handle.is_none() {
        return in_model && own != Some(false) && block == Some(true);
    }
    let leaves = representations(doc, common);
    let is_other = !leaves.is_empty() && !leaves.iter().any(|leaf| is_current(doc, leaf));
    is_other && own.or(block) != Some(false)
}

/// Dónde va, cuánto gira y cuánto mide `insert` en la escala de anotación del dibujo,
/// si guarda una representación para ella que no sea la suya. Sin una para esa
/// escala, vale la suya; si dejó de ser anotativa, ella o su bloque, también.
fn representation<'a>(doc: &'a CadDocument, insert: &Insert) -> Option<&'a ObjectContextKind> {
    let leaves = representations(doc, &insert.common);
    let leaf = leaves.iter().find(|leaf| is_current(doc, leaf));
    let leaf = leaf.or_else(|| leaves.iter().find(|leaf| leaf.is_default));
    let leaf = leaf.or(leaves.first()).filter(|leaf| !leaf.is_default)?;
    let own = says_annotative(&insert.common.extended_data);
    let is_annotative = own.or_else(|| is_block_annotative(doc, insert));
    (is_annotative != Some(false)).then_some(&leaf.kind)
}

/// Lo que ofrece el cuadro: las capas con alguna línea a la vista.
#[derive(Default)]
struct Offered<'a> {
    layers: HashSet<&'a str>,
    /// Los bloques ya vistos enteros: otra inserción no agrega nada.
    blocks: HashSet<Placed<'a>>,
}

impl<'a> Reader<'a> for Offered<'a> {
    fn enters(
        &mut self,
        _sight: &mut Sight<'a>,
        record: &'a BlockRecord,
        on: On<'a>,
        clipped: bool,
    ) -> bool {
        clipped || self.blocks.insert(placed_on(record, on))
    }

    fn object(
        &mut self,
        doc: &'a CadDocument,
        entity: &'a EntityType,
        layer: &'a str,
        place: &Place,
        clips: &[Ring],
    ) {
        if self.layers.contains(layer) || is_note(entity) {
            return;
        }
        let (strokes, _) = curves::strokes(doc, entity, place, EVERYWHERE, Fine::Parts(8));
        if !clipped(strokes, clips, curves::is_fill(entity)).is_empty() {
            self.layers.insert(layer);
        }
    }
}

/// Lo que se lee de las capas elegidas.
struct Chosen<'a> {
    /// El lugar de cada una en la lista, por su nombre como lo compara el dibujo.
    names: HashMap<String, usize>,
    /// El de cada capa del dibujo, si es de las elegidas.
    known: HashMap<&'a str, Option<usize>>,
    zone: [f64; 4],
    lines: Vec<Obstacle>,
    unread: HashSet<Handle>,
    absent: Vec<&'a str>,
    /// Cuáles tienen algo que comparar.
    found: Vec<bool>,
    /// Si cada bloque tiene algo que interese.
    blocks: HashMap<Placed<'a>, bool>,
}

impl<'a> Chosen<'a> {
    fn new(layers: &[String], zone: [f64; 4]) -> Chosen<'a> {
        let mut names = HashMap::new();
        for (k, layer) in layers.iter().enumerate() {
            names.entry(normalize_name(layer)).or_insert(k);
        }
        Chosen {
            names,
            known: HashMap::new(),
            zone,
            lines: Vec::new(),
            unread: HashSet::new(),
            absent: Vec::new(),
            found: vec![false; layers.len()],
            blocks: HashMap::new(),
        }
    }

    fn place_of(&mut self, layer: &'a str) -> Option<usize> {
        let names = &self.names;
        let known = self.known.entry(layer);
        *known.or_insert_with(|| names.get(&normalize_name(layer)).copied())
    }

    fn push(&mut self, points: &[curves::Point], radius: f64) {
        self.lines.push(Obstacle {
            points: points.iter().map(|p| (p[0], p[1])).collect(),
            radius,
        });
    }

    /// Si de la referencia `name`, puesta en `on` y sin cargar, podría venir algo de las
    /// capas elegidas: las suyas empiezan por su nombre, y lo que tenga en la 0 se ve en
    /// la de su inserción.
    fn may_bring(&mut self, name: &str, on: On<'a>) -> bool {
        (!on.off && self.place_of(on.layer).is_some())
            || self.names.keys().any(|layer| belongs(layer, name))
    }

    /// Si el bloque `record`, puesto en `on`, tiene a la vista algo en una de las
    /// capas elegidas, o una inserción de la que falta algo que podría estar en ellas.
    fn matters(&mut self, sight: &mut Sight<'a>, record: &'a BlockRecord, on: On<'a>) -> bool {
        let key = placed_on(record, on);
        if let Some(&known) = self.blocks.get(&key) {
            return known;
        }
        // Mientras se mira, sí: así uno que se contiene a sí mismo no se da por
        // vacío.
        self.blocks.insert(key, true);
        let doc = sight.doc;
        let matters = members(doc, record).any(|entity| {
            let Some(on) = sight.shown(entity, Some(on)) else {
                return false;
            };
            let EntityType::Insert(insert) = entity else {
                return self.place_of(on.layer).is_some();
            };
            match doc.block_records.get(&insert.block_name) {
                Some(inner) if is_absent(doc, inner) => self.may_bring(&inner.name, on),
                Some(inner) => self.matters(sight, inner, on),
                None => true,
            }
        });
        self.blocks.insert(key, matters);
        matters
    }
}

impl<'a> Reader<'a> for Chosen<'a> {
    fn enters(
        &mut self,
        sight: &mut Sight<'a>,
        record: &'a BlockRecord,
        on: On<'a>,
        _clipped: bool,
    ) -> bool {
        self.matters(sight, record, on)
    }

    fn object(
        &mut self,
        doc: &'a CadDocument,
        entity: &'a EntityType,
        layer: &'a str,
        place: &Place,
        clips: &[Ring],
    ) {
        let Some(k) = self.place_of(layer).filter(|_| !is_note(entity)) else {
            return;
        };
        // Lo que un recorte esconde entero no está a la vista. De lo que no se puede leer
        // no se sabe.
        if !self.found[k] {
            self.found[k] = clips.is_empty() || {
                let rough = Fine::Parts(8);
                let (strokes, whole) = curves::strokes(doc, entity, place, EVERYWHERE, rough);
                !whole || !clipped(strokes, clips, curves::is_fill(entity)).is_empty()
            };
        }
        if let Some((center, radius)) = curves::circle(entity, place) {
            let whole = clips
                .iter()
                .all(|c| c.holds(center) && c.far(center) >= radius);
            // Con lo que deja el redondeo: uno de 0,15 m al doble es uno de 0,30.
            if radius <= POST + 1e-9 && whole {
                if !curves::misses(&[center], radius, self.zone) {
                    self.push(&[center], radius);
                }
                return;
            }
        }
        // Un relleno que corta un recorte se lee entero: aunque su contorno pase
        // lejos, el corte puede estar en la zona.
        let filled = !clips.is_empty() && curves::is_fill(entity);
        let zone = if filled { EVERYWHERE } else { self.zone };
        let (strokes, whole) = curves::strokes(doc, entity, place, zone, Fine::Sagitta(SAGITTA));
        if !whole && !is_elsewhere(entity, place, self.zone) {
            self.unread.insert(entity.common().handle);
        }
        // De uno que no se leyó entero no se sabe qué hay dentro.
        let strokes = clipped(strokes, clips, filled && whole);
        // Un relleno redondo, o una polilínea que da la vuelta, también es un poste.
        if let Some((center, radius)) = curves::disc(&strokes, POST + 1e-9).filter(|_| whole) {
            if !curves::misses(&[center], radius, self.zone) {
                self.push(&[center], radius);
            }
            return;
        }
        let strokes = if filled {
            curves::near(&strokes, self.zone)
        } else {
            strokes
        };
        for stroke in strokes {
            self.push(&stroke.points, stroke.sagitta);
        }
    }

    fn absent(&mut self, name: &'a str, on: Option<On<'a>>) {
        let counts = on.is_none_or(|on| self.may_bring(name, on));
        if counts && !self.absent.contains(&name) {
            self.absent.push(name);
        }
    }

    fn misdrawn(&mut self, insert: Handle) {
        self.unread.insert(insert);
    }
}

/// La línea más cercana a donde se hizo clic.
struct Touched<'a> {
    point: curves::Point,
    nearest: f64,
    layer: Option<&'a str>,
}

impl<'a> Reader<'a> for Touched<'a> {
    fn enters(
        &mut self,
        _sight: &mut Sight<'a>,
        _record: &'a BlockRecord,
        _on: On<'a>,
        _clipped: bool,
    ) -> bool {
        true
    }

    fn object(
        &mut self,
        doc: &'a CadDocument,
        entity: &'a EntityType,
        layer: &'a str,
        place: &Place,
        clips: &[Ring],
    ) {
        if is_note(entity) {
            return;
        }
        let click = self.point;
        let around = |far: f64| {
            [
                click[0] - far,
                click[1] - far,
                click[0] + far,
                click[1] + far,
            ]
        };
        // A grandes rasgos primero, y fino solo lo que pueda estar más cerca.
        let mut reach = self.nearest;
        for fine in [Fine::Parts(8), Fine::Parts(512)] {
            let (strokes, _) = curves::strokes(doc, entity, place, around(reach), fine);
            let strokes = clipped(strokes, clips, false);
            let sides = strokes
                .iter()
                .flat_map(|s| s.points.windows(2).map(|w| (w, s.sagitta)));
            let far = sides.map(|(w, sagitta)| to_side(click, [w[0], w[1]]) + sagitta);
            reach = far.fold(reach, f64::min);
        }
        if reach < self.nearest {
            (self.nearest, self.layer) = (reach, Some(layer));
        }
    }
}

/// Lo que no es un obstáculo, y tampoco hay que avisar: textos, cotas y otras
/// notas, puntos, y lo que no se dibuja.
fn is_note(entity: &EntityType) -> bool {
    match entity {
        EntityType::Text(_)
        | EntityType::MText(_)
        | EntityType::AttributeDefinition(_)
        | EntityType::AttributeEntity(_)
        | EntityType::Dimension(_)
        | EntityType::Leader(_)
        | EntityType::MultiLeader(_)
        | EntityType::Tolerance(_)
        | EntityType::Table(_)
        | EntityType::Point(_)
        | EntityType::Wipeout(_)
        | EntityType::Viewport(_)
        | EntityType::Light(_)
        | EntityType::SectionSymbol(_)
        | EntityType::ViewBorder(_)
        | EntityType::Block(_)
        | EntityType::BlockEnd(_)
        | EntityType::Seqend(_) => true,
        EntityType::Extended(extended) => match &extended.data {
            ExtendedEntityData::Camera { .. }
            | ExtendedEntityData::SectionObject(_)
            | ExtendedEntityData::ArcAlignedText(_)
            | ExtendedEntityData::RemoteText(_)
            | ExtendedEntityData::GeoPositionMarker(_)
            | ExtendedEntityData::LayoutPrintConfig(_)
            | ExtendedEntityData::Legacy(_)
            | ExtendedEntityData::DynamicBlock(_) => true,
            ExtendedEntityData::Arch(data) => data.civil_kind() == Some(CivilKind::Label),
            _ => false,
        },
        _ => false,
    }
}

/// Si `entity`, que no se puede leer, está fuera de `zone`. Solo de una imagen y de
/// una malla se sabe dónde están.
fn is_elsewhere(entity: &EntityType, place: &Place, zone: [f64; 4]) -> bool {
    let corners: Vec<Vector3> = match entity {
        EntityType::RasterImage(image) => image.corners().to_vec(),
        EntityType::Mesh(mesh) => mesh.vertices.clone(),
        EntityType::PolyfaceMesh(mesh) => mesh.vertices.iter().map(|v| v.location).collect(),
        EntityType::PolygonMesh(mesh) => mesh.vertices.iter().map(|v| v.location).collect(),
        _ => return false,
    };
    let corners: Vec<curves::Point> = corners.iter().map(|p| place.point(*p)).collect();
    !corners.is_empty() && curves::misses(&corners, 0.0, zone)
}

// --- Los recortes (XCLIP) ---

/// El recorte de `insert`, si tiene uno y está activo.
fn clip_of<'a>(doc: &'a CadDocument, insert: &Insert) -> Option<&'a SpatialFilter> {
    let own = insert.common.xdictionary_handle?;
    let filter = entry(doc, entry(doc, own, "ACAD_FILTER")?, "SPATIAL")?;
    match doc.objects.get(&filter)? {
        ObjectType::SpatialFilter(f) if f.display_enabled && f.boundary_points.len() > 1 => Some(f),
        _ => None,
    }
}

/// La inversa de `matrix`, que gira, escala y corre.
fn inverse(matrix: &Matrix4) -> Option<Matrix4> {
    let turn = matrix.to_matrix3().inverse()?;
    let moved = Vector3::new(matrix.m[0][3], matrix.m[1][3], matrix.m[2][3]);
    let back = -(turn * moved);
    let mut inverse = Matrix4::from_matrix3(turn);
    (inverse.m[0][3], inverse.m[1][3], inverse.m[2][3]) = (back.x, back.y, back.z);
    Some(inverse)
}

impl Ring {
    /// El borde del recorte `clip` de una inserción cuyo bloque lleva `to_world` a
    /// las coordenadas del dibujo. Dos puntos son un rectángulo.
    fn of(clip: &SpatialFilter, to_world: &Transform, meters_per_unit: f64) -> Option<Ring> {
        // Del plano del recorte al dibujo en que se recortó, y de ahí al bloque: el
        // recorte se mueve con su inserción.
        let to_drawing = inverse(&clip.clip_bound_transform).unwrap_or_else(Matrix4::identity);
        let to_block = Transform::from_matrix(clip.inverse_block_transform * to_drawing);
        let place = Place::new(&to_block.then(to_world), meters_per_unit);
        let corners: Vec<[f64; 2]> = match clip.boundary_points[..] {
            [a, b] => vec![[a.x, a.y], [b.x, a.y], [b.x, b.y], [a.x, b.y]],
            _ => clip.boundary_points.iter().map(|p| [p.x, p.y]).collect(),
        };
        let corners: Vec<curves::Point> = corners
            .iter()
            .map(|p| place.point(Vector3::new(p[0], p[1], 0.0)))
            .collect();
        let next = corners.iter().cycle().skip(1);
        let sides = corners.iter().zip(next).map(|(a, b)| [*a, *b]);
        (corners.len() > 2).then(|| Ring::new(sides.collect()))
    }

    /// Las partes de la línea `points` que quedan dentro.
    fn cut(&self, points: &[curves::Point]) -> Vec<Vec<curves::Point>> {
        let mut parts: Vec<Vec<curves::Point>> = Vec::new();
        for w in points.windows(2) {
            let (a, v) = (w[0], [w[1][0] - w[0][0], w[1][1] - w[0][1]]);
            let mut at = vec![0.0, 1.0];
            for [c, d] in &self.sides {
                let side = [d[0] - c[0], d[1] - c[1]];
                let across = v[0] * side[1] - v[1] * side[0];
                let from = [c[0] - a[0], c[1] - a[1]];
                let t = (from[0] * side[1] - from[1] * side[0]) / across;
                let u = (from[0] * v[1] - from[1] * v[0]) / across;
                // Con los dos paralelos no hay cruce, y nada se cumple.
                if t > 0.0 && t < 1.0 && (-1e-9..=1.0 + 1e-9).contains(&u) {
                    at.push(t);
                }
            }
            at.sort_by(f64::total_cmp);
            let point = |t: f64| match t {
                1.0 => w[1],
                t => [a[0] + v[0] * t, a[1] + v[1] * t],
            };
            for t in at.windows(2) {
                if t[1] - t[0] < 1e-12 || !self.holds(point((t[0] + t[1]) / 2.0)) {
                    continue;
                }
                let (from, to) = (point(t[0]), point(t[1]));
                match parts.last_mut() {
                    Some(part) if part.last() == Some(&from) => part.push(to),
                    _ => parts.push(vec![from, to]),
                }
            }
        }
        parts
    }
}

/// Lo que se ve de `strokes` dentro de todos los recortes `clips`. Un relleno
/// (`filled`), además, termina en el borde que lo corta.
fn clipped(strokes: Vec<Stroke>, clips: &[Ring], filled: bool) -> Vec<Stroke> {
    if clips.is_empty() {
        return strokes;
    }
    let within = |points: Vec<curves::Point>, but: Option<usize>| {
        let others = clips.iter().enumerate().filter(|(k, _)| Some(*k) != but);
        others.fold(vec![points], |parts, (_, clip)| {
            parts.iter().flat_map(|part| clip.cut(part)).collect()
        })
    };
    let mut seen: Vec<Stroke> = Vec::new();
    if filled {
        let fill = Ring::along(&strokes);
        for (k, clip) in clips.iter().enumerate() {
            let borders = clip.sides.iter().flat_map(|side| fill.cut(side));
            let borders = borders.flat_map(|part| within(part, Some(k)));
            seen.extend(borders.map(|points| Stroke {
                points,
                sagitta: 0.0,
            }));
        }
    }
    for stroke in strokes {
        let parts = within(stroke.points, None).into_iter();
        seen.extend(parts.map(|points| Stroke {
            points,
            sagitta: stroke.sagitta,
        }));
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curves::courses;
    use crate::doc::fake::FakeDoc;
    use codec::entities::{
        Arc, Block, BoundaryEdge, BoundaryPath, BoundaryPathFlags, Circle, CircularArcEdge,
        Ellipse, EllipticArcEdge, Face3D, Hatch, HatchStyleType, Helix, Insert, InvisibleEdgeFlags,
        Line, LineEdge, LwPolyline, MLine, MLineFlags, MLineJustification, Polyline, Polyline2D,
        Polyline3D, PolylineEdge, PolylineFlags, RasterImage, Ray, Solid, Solid3D, Spline,
        SplineEdge, Text, UnknownEntity, Vertex2D, VertexFlags, XLine,
    };
    use codec::objects::{
        Dictionary, HatchScaleContext, MLineStyle, MLineStyleElement, ObjectContextData,
        ObjectType, Scale, SpatialFilter,
    };
    use codec::tables::{BlockRecord, Layer};
    use codec::types::{Color, Matrix4, Vector2, Vector3};
    use codec::EntityType;
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

    const ALL: [f64; 4] = EVERYWHERE;
    /// La flecha con que se parte una curva (m).
    const CHORD: f64 = 0.0005;

    fn v3(x: f64, y: f64) -> Vector3 {
        Vector3::new(x, y, 0.0)
    }

    fn on(layer: &str, mut entity: EntityType) -> EntityType {
        entity.common_mut().layer = layer.into();
        entity
    }

    fn line(a: Point, b: Point) -> EntityType {
        EntityType::Line(Line::from_points(v3(a.0, a.1), v3(b.0, b.1)))
    }

    fn circle(center: Point, radius: f64) -> EntityType {
        EntityType::Circle(Circle::from_center_radius(v3(center.0, center.1), radius))
    }

    fn arc(center: Point, radius: f64, from: f64, to: f64) -> Arc {
        Arc::from_center_radius_angles(v3(center.0, center.1), radius, from, to)
    }

    fn polyline(vertices: &[(f64, f64, f64)], closed: bool) -> LwPolyline {
        let mut p = LwPolyline::new();
        for &(x, y, bulge) in vertices {
            p.add_point_with_bulge(Vector2::new(x, y), bulge);
        }
        p.is_closed = closed;
        p
    }

    /// Una curva de Bézier: una spline cúbica de un solo tramo.
    fn bezier(points: [Point; 4]) -> Spline {
        Spline {
            degree: 3,
            knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            control_points: points.iter().map(|p| v3(p.0, p.1)).collect(),
            ..Spline::new()
        }
    }

    fn add(doc: &mut FakeDoc, entity: EntityType) -> Handle {
        doc.doc.add_entity(entity).unwrap()
    }

    /// Un dibujo en metros con `entities` en la capa MURO.
    fn walls(entities: Vec<EntityType>) -> FakeDoc {
        let mut doc = FakeDoc::with_insunits(6);
        for entity in entities {
            add(&mut doc, on("MURO", entity));
        }
        doc
    }

    /// La capa `name`, apagada o congelada.
    fn state(doc: &mut FakeDoc, name: &str, off: bool, frozen: bool) {
        let mut layer = Layer::new(name);
        layer.handle = doc.doc.allocate_handle();
        layer.flags.off = off;
        layer.flags.frozen = frozen;
        doc.doc.layers.add_or_replace(layer);
    }

    /// Un bloque con `members`, sin insertar; `change` le pone lo demás.
    fn block_as(
        doc: &mut FakeDoc,
        name: &str,
        members: Vec<EntityType>,
        change: impl Fn(&mut BlockRecord),
    ) {
        let mut record = BlockRecord::new(name);
        record.handle = doc.doc.allocate_handle();
        change(&mut record);
        let owner = record.handle;
        doc.doc.block_records.add(record).unwrap();
        for mut member in members {
            member.common_mut().owner_handle = owner;
            add(doc, member);
        }
    }

    fn block(doc: &mut FakeDoc, name: &str, members: Vec<EntityType>) {
        block_as(doc, name, members, |_| {});
    }

    /// Una referencia externa, como la deja OCS al abrir el dibujo: un bloque con
    /// lo que trae el archivo.
    fn reference(doc: &mut FakeDoc, name: &str, members: Vec<EntityType>) {
        block_as(doc, name, members, |record| {
            record.flags.is_xref = true;
            record.xref_path = format!("{name}.dwg");
        });
    }

    fn insert(name: &str, layer: &str, at: Point) -> Insert {
        let mut i = Insert::new(name, v3(at.0, at.1));
        i.common.layer = layer.into();
        i
    }

    fn read_in(doc: &FakeDoc, layers: &[&str]) -> Read {
        let layers: Vec<String> = layers.iter().map(|l| l.to_string()).collect();
        read(&doc.doc, &layers, 1.0, ALL)
    }

    /// Lo que se lee en la capa MURO.
    fn seen(doc: &FakeDoc) -> Vec<Obstacle> {
        read_in(doc, &["MURO"]).lines
    }

    fn to_chord(p: Point, a: Point, b: Point) -> f64 {
        let v = (b.0 - a.0, b.1 - a.1);
        let size = v.0 * v.0 + v.1 * v.1;
        let t = if size > 0.0 {
            (((p.0 - a.0) * v.0 + (p.1 - a.1) * v.1) / size).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (a.0 + v.0 * t - p.0).hypot(a.1 + v.1 * t - p.1)
    }

    /// A cuánto queda `p` de lo leído, con sus radios: cero o menos si está encima.
    fn away(lines: &[Obstacle], p: Point) -> f64 {
        let from = |o: &Obstacle| {
            let far = match o.points[..] {
                [only] => to_chord(p, only, only),
                _ => o
                    .points
                    .windows(2)
                    .map(|w| to_chord(p, w[0], w[1]))
                    .fold(f64::MAX, f64::min),
            };
            far - o.radius
        };
        lines.iter().map(from).fold(f64::MAX, f64::min)
    }

    fn long(lines: &[Obstacle]) -> f64 {
        let size = |w: &[Point]| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
        lines
            .iter()
            .flat_map(|o| o.points.windows(2))
            .map(size)
            .sum()
    }

    /// La caja de lo leído, sin sus radios.
    fn extent(lines: &[Obstacle]) -> [f64; 4] {
        let start = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        lines.iter().flat_map(|o| &o.points).fold(start, |b, p| {
            [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]
        })
    }

    #[track_caller]
    fn close(a: f64, b: f64, e: f64) {
        assert!((a - b).abs() <= e, "{a} != {b}");
    }

    #[track_caller]
    fn close_all<const N: usize>(a: [f64; N], b: [f64; N], e: f64) {
        for k in 0..N {
            assert!((a[k] - b[k]).abs() <= e, "{a:?} != {b:?}");
        }
    }

    /// Las `y` (enteras) en que empieza cada línea leída en `layer`.
    fn rows(doc: &FakeDoc, layer: &str) -> Vec<i64> {
        let lines = read_in(doc, &[layer]).lines;
        let mut rows: Vec<i64> = lines.iter().map(|o| o.points[0].1.round() as i64).collect();
        rows.sort();
        rows
    }

    /// Un número al azar entre `from` y `to`, siempre los mismos.
    struct Dice(u64);

    impl Dice {
        fn roll(&mut self, from: f64, to: f64) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            from + (to - from) * (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    // --- Las clases de objetos ---

    #[test]
    fn a_line_is_read_as_it_is() {
        let r = read_in(&walls(vec![line((1.5, -2.0), (7.25, 3.0))]), &["MURO"]);
        let expected = Obstacle {
            points: vec![(1.5, -2.0), (7.25, 3.0)],
            radius: 0.0,
        };
        assert_eq!(r.lines, [expected]);
        assert_eq!((r.unread, r.missing.len()), (0, 0));
        // Una de muchos rectos es un solo obstáculo, y una cerrada vuelve a su
        // comienzo. Donde deja de ser recta empieza otro, con su flecha.
        let square = [
            (0.0, 0.0, 0.0),
            (4.0, 0.0, 0.0),
            (4.0, 4.0, 0.0),
            (0.0, 4.0, 0.0),
        ];
        let lines = seen(&walls(vec![EntityType::LwPolyline(polyline(
            &square, true,
        ))]));
        let corners = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0), (0.0, 0.0)];
        assert_eq!((lines.len(), &lines[0].points), (1, &corners));
        let bent = [
            (0.0, 0.0, 0.0),
            (4.0, 0.0, 0.5),
            (4.0, 4.0, 0.0),
            (0.0, 4.0, 0.0),
        ];
        let lines = seen(&walls(vec![EntityType::LwPolyline(polyline(&bent, false))]));
        let straight: Vec<bool> = lines.iter().map(|o| o.radius == 0.0).collect();
        assert_eq!(straight, [true, false, true]);
        assert_eq!(lines[1].points[0], (4.0, 0.0));
        assert_eq!(lines[1].points.last(), Some(&(4.0, 4.0)));
        // Los arcos seguidos son uno solo, aunque tengan otro radio.
        let wave = [
            (0.0, 0.0, 0.3),
            (7.0, 1.0, -0.9),
            (12.0, 5.0, 0.2),
            (20.0, 3.0, 0.0),
        ];
        let lines = seen(&walls(vec![EntityType::LwPolyline(polyline(&wave, false))]));
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].radius, CHORD);
    }

    /// De cada clase de objeto se lee su línea entera y nada más: pasa por sus
    /// puntos y mide lo que mide.
    #[test]
    fn every_kind_of_line_is_read_whole() {
        let ellipse = |from: f64, to: f64| {
            let mut e = Ellipse::from_center_axes(v3(1.0, 2.0), v3(10.0, 0.0), 0.5);
            (e.start_parameter, e.end_parameter) = (from, to);
            EntityType::Ellipse(e)
        };
        // El perímetro de una elipse de semiejes 10 y 5.
        const AROUND: f64 = 48.442_241_1;
        let curved = [(0.0, 0.0, 1.0), (20.0, 0.0, 0.0), (20.0, 10.0, 0.0)];
        let mut heavy = Polyline2D::new();
        for (x, y, bulge) in curved {
            heavy.add_vertex(Vertex2D::new(v3(x, y)).with_bulge(bulge));
        }
        let spatial = [(0.0, 0.0, 1.0), (3.0, 4.0, 9.0), (3.0, 10.0, 2.0)];
        let spatial = spatial.map(|(x, y, z)| Vector3::new(x, y, z)).to_vec();
        let curve = bezier([(0.0, 0.0), (20.0, 0.0), (40.0, 20.0), (60.0, 20.0)]);
        let curve_long = {
            let run = &courses(&EntityType::Spline(curve.clone()), 0.01)[0].run;
            let size = |w: &[[f64; 2]]| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
            run.points.windows(2).map(size).sum::<f64>()
        };
        let fit = Spline {
            fit_points: vec![v3(0.0, 0.0), v3(10.0, 10.0), v3(40.0, 40.0)],
            ..Spline::new()
        };
        let mut open = curve.clone();
        open.flags.closed = true;
        let mut helix = Helix::new();
        helix.spline = curve.clone();
        // Una suavizada guarda también su polígono de control, que no se ve; si no
        // tiene otra cosa, sí.
        let smoothed = |kinds: [VertexFlags; 4]| {
            let mut p = Polyline2D::new();
            for ((x, y), flags) in [(0.0, 9.0), (0.0, 0.0), (5.0, 0.0), (9.0, 0.0)]
                .into_iter()
                .zip(kinds)
            {
                let mut v = Vertex2D::new(v3(x, y));
                v.flags = flags;
                p.add_vertex(v);
            }
            EntityType::Polyline2D(p)
        };
        let (control, fitted) = (VertexFlags::SPLINE_CONTROL, VertexFlags::SPLINE_VERTEX);
        let square = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)].map(|(x, y)| v3(x, y));
        let [a, b, c, d] = square;
        let hidden = InvisibleEdgeFlags::from_bits(5);
        let cases: Vec<(&str, EntityType, Vec<Point>, f64)> = vec![
            (
                "un arco",
                EntityType::Arc(arc((0.0, 0.0), 10.0, 0.0, FRAC_PI_2)),
                vec![(10.0, 0.0), (50f64.sqrt(), 50f64.sqrt()), (0.0, 10.0)],
                5.0 * PI,
            ),
            (
                "un arco de una vuelta entera",
                EntityType::Arc(arc((0.0, 0.0), 10.0, 0.0, TAU)),
                vec![(10.0, 0.0), (0.0, 10.0), (-10.0, 0.0), (0.0, -10.0)],
                20.0 * PI,
            ),
            (
                "un círculo",
                circle((5.0, 5.0), 10.0),
                vec![(15.0, 5.0), (5.0, 15.0), (-5.0, 5.0), (5.0, -5.0)],
                20.0 * PI,
            ),
            (
                "una elipse",
                ellipse(0.0, TAU),
                vec![(11.0, 2.0), (1.0, 7.0), (-9.0, 2.0), (1.0, -3.0)],
                AROUND,
            ),
            (
                "media elipse, pasando por el cero",
                ellipse(1.5 * PI, FRAC_PI_2),
                vec![(1.0, -3.0), (11.0, 2.0), (1.0, 7.0)],
                AROUND / 2.0,
            ),
            (
                "una polilínea con un arco",
                EntityType::LwPolyline(polyline(&curved, false)),
                vec![(0.0, 0.0), (10.0, -10.0), (20.0, 5.0), (20.0, 10.0)],
                10.0 * PI + 10.0,
            ),
            (
                "una polilínea cerrada",
                EntityType::LwPolyline(polyline(&curved, true)),
                vec![(10.0, -10.0), (10.0, 5.0)],
                10.0 * PI + 10.0 + 500f64.sqrt(),
            ),
            (
                "una polilínea antigua",
                EntityType::Polyline2D(heavy),
                vec![(0.0, 0.0), (10.0, -10.0), (20.0, 5.0), (20.0, 10.0)],
                10.0 * PI + 10.0,
            ),
            (
                "una polilínea en el espacio",
                EntityType::Polyline3D(Polyline3D::from_points(spatial.clone())),
                vec![(0.0, 0.0), (3.0, 4.0), (3.0, 7.0), (3.0, 10.0)],
                11.0,
            ),
            (
                "una polilínea 3D antigua",
                EntityType::Polyline(Polyline::from_points(spatial)),
                vec![(0.0, 0.0), (3.0, 4.0), (3.0, 7.0), (3.0, 10.0)],
                11.0,
            ),
            (
                "una spline",
                EntityType::Spline(curve),
                vec![(0.0, 0.0), (30.0, 10.0), (60.0, 20.0)],
                curve_long,
            ),
            (
                "una spline cerrada cuyas puntas no se tocan",
                EntityType::Spline(open),
                vec![(30.0, 10.0), (15.0, 5.0)],
                curve_long + 4000f64.sqrt(),
            ),
            (
                "una hélice",
                EntityType::Helix(Box::new(helix)),
                vec![(0.0, 0.0), (30.0, 10.0), (60.0, 20.0)],
                curve_long,
            ),
            (
                "una polilínea suavizada",
                smoothed([control, fitted, fitted, fitted]),
                vec![(0.0, 0.0), (9.0, 0.0)],
                9.0,
            ),
            (
                "una polilínea con solo su polígono de control",
                smoothed([control; 4]),
                vec![(0.0, 9.0), (9.0, 0.0)],
                18.0,
            ),
            (
                "una spline por sus puntos de ajuste",
                EntityType::Spline(fit),
                vec![(0.0, 0.0), (10.0, 10.0), (25.0, 25.0), (40.0, 40.0)],
                40.0 * 2f64.sqrt(),
            ),
            (
                "un sólido, que guarda sus esquinas en zigzag",
                EntityType::Solid(Solid::new(a, b, d, c)),
                vec![(2.0, 0.0), (4.0, 1.0), (2.0, 2.0), (0.0, 1.0)],
                12.0,
            ),
            (
                "un sólido de tres esquinas",
                EntityType::Solid(Solid::triangle(a, b, c)),
                vec![(2.0, 0.0), (4.0, 1.0), (2.0, 1.0)],
                6.0 + 20f64.sqrt(),
            ),
            (
                "una cara, con dos bordes ocultos",
                EntityType::Face3D(Face3D::new(a, b, c, d).with_invisible_edges(hidden)),
                vec![(2.0, 0.0), (4.0, 1.0), (2.0, 2.0), (0.0, 1.0)],
                12.0,
            ),
        ];
        for (name, entity, points, length) in cases {
            let r = read_in(&walls(vec![entity]), &["MURO"]);
            assert_eq!((r.unread, r.missing.len()), (0, 0), "{name}");
            for p in points {
                assert!(
                    away(&r.lines, p) <= 1e-9,
                    "{name}: {p:?}, {}",
                    away(&r.lines, p)
                );
            }
            let read = long(&r.lines);
            assert!(
                (read - length).abs() <= 1e-3 * length,
                "{name}: {read} != {length}"
            );
        }
    }

    /// Una elipse entera puede terminar algo más allá de una vuelta: un DXF redondea su
    /// final a 6,28319 o a 6,2832. Es la elipse, y no lo que le sobra.
    #[test]
    fn an_ellipse_that_ends_past_a_full_turn_is_whole() {
        for end in [TAU + 4.7e-6, TAU + 1.5e-5] {
            let mut oval = Ellipse::from_center_axes(v3(1.0, 2.0), v3(10.0, 0.0), 0.5);
            oval.end_parameter = end;
            let mut hatch = Hatch::new();
            let mut path = BoundaryPath::external();
            path.add_edge(BoundaryEdge::EllipticArc(EllipticArcEdge {
                center: Vector2::new(1.0, 2.0),
                major_axis_endpoint: Vector2::new(10.0, 0.0),
                minor_axis_ratio: 0.5,
                start_angle: 0.0,
                end_angle: end,
                counter_clockwise: true,
            }));
            hatch.paths.push(path);
            for entity in [
                EntityType::Ellipse(oval),
                EntityType::Hatch(Box::new(hatch)),
            ] {
                let lines = seen(&walls(vec![entity]));
                close_all(extent(&lines), [-9.0, -3.0, 11.0, 7.0], 1e-6);
                close(long(&lines), 48.442_241_1, 1e-2);
            }
        }
        // Un poste también.
        let mut post = Ellipse::from_center_axes(v3(5.0, 6.0), v3(0.0, 0.1), 1.0);
        post.end_parameter = TAU + 4.7e-6;
        let post = seen(&walls(vec![EntityType::Ellipse(post)]));
        assert_eq!(post[0].points, [(5.0, 6.0)]);
    }

    /// De un sombreado se lee su contorno: el de afuera y el de sus huecos, con
    /// rectos, arcos (en los dos sentidos), elipses, splines y polilíneas.
    #[test]
    fn a_hatch_is_its_outline() {
        let at = |x: f64, y: f64| Vector2::new(x, y);
        let straight = |a: Point, b: Point| {
            BoundaryEdge::Line(LineEdge {
                start: at(a.0, a.1),
                end: at(b.0, b.1),
            })
        };
        let round = |center: Point, radius: f64, from: f64, to: f64, ccw: bool| {
            BoundaryEdge::CircularArc(CircularArcEdge {
                center: at(center.0, center.1),
                radius,
                start_angle: from,
                end_angle: to,
                counter_clockwise: ccw,
            })
        };
        let oval = |from: f64, to: f64, ccw: bool| {
            BoundaryEdge::EllipticArc(EllipticArcEdge {
                center: at(0.0, 0.0),
                major_axis_endpoint: at(10.0, 0.0),
                minor_axis_ratio: 0.5,
                start_angle: from,
                end_angle: to,
                counter_clockwise: ccw,
            })
        };
        let hatch = |paths: Vec<Vec<BoundaryEdge>>| {
            let mut h = Hatch::new();
            for edges in paths {
                let mut path = BoundaryPath::external();
                edges.into_iter().for_each(|edge| path.add_edge(edge));
                h.paths.push(path);
            }
            EntityType::Hatch(Box::new(h))
        };
        let corners = [(0.0, 0.0), (10.0, 0.0), (10.0, 5.0), (0.0, 5.0)];
        let ring = |closed: bool| {
            let corners = corners.iter().map(|p| at(p.0, p.1)).collect();
            BoundaryEdge::Polyline(PolylineEdge::new(corners, closed))
        };
        let wave = BoundaryEdge::Spline(SplineEdge {
            degree: 3,
            rational: false,
            periodic: false,
            knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            control_points: vec![v3(0.0, 0.0), v3(0.0, 8.0), v3(10.0, 8.0), v3(10.0, 0.0)],
            fit_points: Vec::new(),
            start_tangent: at(0.0, 0.0),
            end_tangent: at(0.0, 0.0),
        });
        // Con sus pesos, un cuarto de círculo exacto de 30 m de radio.
        let quarter = BoundaryEdge::Spline(SplineEdge {
            degree: 2,
            rational: true,
            periodic: false,
            knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            control_points: vec![
                Vector3::new(30.0, 0.0, 1.0),
                Vector3::new(30.0, 30.0, 0.5f64.sqrt()),
                Vector3::new(0.0, 30.0, 1.0),
            ],
            fit_points: Vec::new(),
            start_tangent: at(0.0, 0.0),
            end_tangent: at(0.0, 0.0),
        });
        let cases: Vec<(&str, EntityType, Vec<Point>, Option<f64>)> = vec![
            (
                "una spline con pesos",
                hatch(vec![vec![
                    straight((0.0, 0.0), (30.0, 0.0)),
                    quarter,
                    straight((0.0, 30.0), (0.0, 0.0)),
                ]]),
                vec![(450f64.sqrt(), 450f64.sqrt()), (15.0, 0.0), (0.0, 15.0)],
                Some(60.0 + 15.0 * PI),
            ),
            (
                "una polilínea y un hueco redondo",
                hatch(vec![
                    vec![ring(true)],
                    vec![round((5.0, 2.5), 1.0, 0.0, TAU, true)],
                ]),
                vec![(5.0, 0.0), (10.0, 2.5), (0.0, 2.5), (6.0, 2.5), (5.0, 1.5)],
                Some(30.0 + TAU),
            ),
            (
                "una polilínea que no dice que se cierra",
                hatch(vec![vec![ring(false)]]),
                vec![(0.0, 2.5)],
                Some(30.0),
            ),
            (
                // El de la izquierda gira como el reloj: de 90° a −90° por 0°.
                "rectos y arcos en los dos sentidos",
                hatch(vec![vec![
                    straight((0.0, 0.0), (10.0, 0.0)),
                    round((10.0, 5.0), 5.0, 1.5 * PI, FRAC_PI_2, true),
                    straight((10.0, 10.0), (0.0, 10.0)),
                    round((0.0, 5.0), 5.0, 1.5 * PI, FRAC_PI_2, false),
                ]]),
                vec![(5.0, 0.0), (15.0, 5.0), (5.0, 10.0), (5.0, 5.0)],
                Some(20.0 + 10.0 * PI),
            ),
            (
                "media elipse por arriba",
                hatch(vec![vec![
                    oval(0.0, PI, true),
                    straight((-10.0, 0.0), (10.0, 0.0)),
                ]]),
                vec![(0.0, 5.0), (0.0, 0.0)],
                Some(20.0 + 48.442_241_1 / 2.0),
            ),
            (
                "media elipse por abajo",
                hatch(vec![vec![
                    oval(0.0, PI, false),
                    straight((-10.0, 0.0), (10.0, 0.0)),
                ]]),
                vec![(0.0, -5.0), (0.0, 0.0)],
                Some(20.0 + 48.442_241_1 / 2.0),
            ),
            (
                "una spline y lo que falta para cerrarla",
                hatch(vec![vec![wave]]),
                vec![(5.0, 6.0), (5.0, 0.0)],
                None,
            ),
        ];
        for (name, entity, points, length) in cases {
            let r = read_in(&walls(vec![entity]), &["MURO"]);
            assert_eq!((r.unread, r.missing.len()), (0, 0), "{name}");
            for p in points {
                assert!(
                    away(&r.lines, p) <= 1e-9,
                    "{name}: {p:?}, {}",
                    away(&r.lines, p)
                );
            }
            if let Some(length) = length {
                let read = long(&r.lines);
                assert!(
                    (read - length).abs() <= 1e-3 * length,
                    "{name}: {read} != {length}"
                );
            }
        }
        // El recuadro que rodea un texto dentro del sombreado no es de su contorno.
        let mut h = Hatch::new();
        for flags in [1, 8, 128] {
            let mut path = BoundaryPath::with_flags(BoundaryPathFlags::from_bits(flags));
            path.add_edge(ring(true));
            h.paths.push(path);
        }
        close(
            long(&seen(&walls(vec![EntityType::Hatch(Box::new(h))]))),
            30.0,
            1e-9,
        );
    }

    /// Un cuadrado de medio lado `half` en torno al origen.
    fn square(half: f64) -> BoundaryEdge {
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let corners = corners.map(|(x, y)| Vector2::new(x * half, y * half));
        BoundaryEdge::Polyline(PolylineEdge::new(corners.to_vec(), true))
    }

    /// De los contornos de un sombreado cuentan los que se ven: según su estilo de
    /// islas, las marcas de cada uno y, donde faltan, cuántos lo rodean.
    #[test]
    fn a_hatch_shows_the_loops_of_its_island_style() {
        use HatchStyleType::{Ignore, Normal, Outer};
        // Cuatro cuadrados, uno dentro de otro, de 40, 30, 20 y 10 m de contorno.
        for (style, flags, length) in [
            (Normal, [3, 6, 6, 6], 100.0),
            (Normal, [0; 4], 100.0),
            (Normal, [1, 16, 0, 0], 70.0),
            (Outer, [1, 16, 0, 0], 70.0),
            (Outer, [3, 18, 6, 6], 70.0),
            (Outer, [0; 4], 70.0),
            (Ignore, [1, 16, 0, 0], 40.0),
            (Ignore, [0; 4], 40.0),
            (Ignore, [1, 1, 0, 0], 70.0),
        ] {
            let hatch = |inside_out: bool| {
                let mut h = Hatch::new();
                h.style = style;
                for (flags, half) in flags.into_iter().zip([5.0, 3.75, 2.5, 1.25]) {
                    let mut path = BoundaryPath::with_flags(BoundaryPathFlags::from_bits(flags));
                    path.edges.push(square(half));
                    h.paths.push(path);
                }
                if inside_out {
                    h.paths.reverse();
                }
                walls(vec![EntityType::Hatch(Box::new(h))])
            };
            for inside_out in [false, true] {
                let doc = hatch(inside_out);
                let lines = seen(&doc);
                assert!(
                    (long(&lines) - length).abs() <= 1e-9 && away(&lines, (5.0, 0.0)) <= 1e-9,
                    "{style:?} {flags:?}: {}",
                    long(&lines)
                );
                // La zona no cambia cuáles son.
                let zone = [-1.0, -1.0, 4.0, 1.0];
                let near = read(&doc.doc, &["MURO".to_string()], 1.0, zone).lines;
                assert!(near.iter().all(|o| away(&lines, o.points[0]) <= 1e-9));
                let inner = away(&near, (2.5, 0.0)) <= 1e-9;
                assert_eq!(inner, length > 70.0, "{style:?} {flags:?}");
            }
        }
        // Lado a lado, ninguno rodea al otro, aunque se toquen.
        let mut h = Hatch::new();
        h.style = Outer;
        for x in [0.0, 2.0, 4.0] {
            let ring = [(x, 0.0), (x + 2.0, 0.0), (x + 2.0, 2.0), (x, 2.0)];
            let ring = ring.iter().map(|p| Vector2::new(p.0, p.1)).collect();
            let mut path = BoundaryPath::new();
            path.edges
                .push(BoundaryEdge::Polyline(PolylineEdge::new(ring, true)));
            h.paths.push(path);
        }
        close(
            long(&seen(&walls(vec![EntityType::Hatch(Box::new(h))]))),
            24.0,
            1e-9,
        );
        // Un contorno marcado como abierto no se rellena; con un patrón de líneas, sí.
        for (is_solid, length) in [(true, 40.0), (false, 60.0)] {
            let mut h = Hatch::new();
            h.is_solid = is_solid;
            for (flags, half) in [(1, 5.0), (1 | 32, 2.5)] {
                let mut path = BoundaryPath::with_flags(BoundaryPathFlags::from_bits(flags));
                path.edges.push(square(half));
                h.paths.push(path);
            }
            close(
                long(&seen(&walls(vec![EntityType::Hatch(Box::new(h))]))),
                length,
                1e-9,
            );
        }
        // Las marcas de uno sin bordes no dicen nada de los demás.
        let mut h = Hatch::new();
        h.style = Ignore;
        h.paths.push(BoundaryPath::external());
        let mut path = BoundaryPath::new();
        path.edges.push(square(5.0));
        h.paths.push(path);
        close(
            long(&seen(&walls(vec![EntityType::Hatch(Box::new(h))]))),
            40.0,
            1e-9,
        );
    }

    /// Los bordes de un contorno pueden venir en cualquier orden y sentido, y sin
    /// llegar a tocarse: el relleno los une por sus puntas más cercanas.
    #[test]
    fn the_edges_of_a_hatch_come_in_any_order() {
        let corners = [
            (0.0, 0.0),
            (8.0, 0.0),
            (8.0, 8.0),
            (6.0, 8.0),
            (6.0, 2.0),
            (2.0, 2.0),
            (2.0, 8.0),
            (0.0, 8.0),
        ];
        let of = |edges: Vec<BoundaryEdge>| {
            let mut path = BoundaryPath::external();
            edges.into_iter().for_each(|edge| path.add_edge(edge));
            let mut h = Hatch::new();
            h.paths.push(path);
            let r = read_in(&walls(vec![EntityType::Hatch(Box::new(h))]), &["MURO"]);
            assert_eq!(r.unread, 0);
            r.lines
        };
        let edge = |a: Point, b: Point| {
            BoundaryEdge::Line(LineEdge {
                start: Vector2::new(a.0, a.1),
                end: Vector2::new(b.0, b.1),
            })
        };
        // Una U. En su boca no hay nada.
        for order in [
            [0, 1, 2, 3, 4, 5, 6, 7],
            [2, 0, 5, 7, 1, 3, 4, 6],
            [6, 1, 4, 3, 0, 7, 2, 5],
        ] {
            for backwards in [0u32, 0b1010_1010, 0b0110_1001] {
                let edges = order.map(|k| {
                    let (a, b) = (corners[k], corners[(k + 1) % 8]);
                    if backwards >> k & 1 == 1 {
                        edge(b, a)
                    } else {
                        edge(a, b)
                    }
                });
                let lines = of(edges.to_vec());
                assert!(
                    (long(&lines) - 44.0).abs() <= 1e-9 && away(&lines, (4.0, 6.0)) >= 2.0 - 1e-9,
                    "{order:?} {backwards:b}: {}",
                    long(&lines)
                );
            }
        }
        // Con huecos entre los bordes, el relleno tiene un lado en cada uno.
        let lines = of(vec![
            edge((0.0, 0.0), (8.0, 0.0)),
            edge((8.0, 5.0), (0.0, 5.0)),
        ]);
        assert!(away(&lines, (8.0, 2.0)) <= 1e-9 && away(&lines, (0.0, 3.0)) <= 1e-9);
        close(long(&lines), 26.0, 1e-9);
        // Dos cuadrados en un mismo contorno: entre uno y otro no hay nada.
        let pair = [0.0, 6.0].iter().flat_map(|x| {
            let corners = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
            let corners = corners.map(|p| (p.0 + x, p.1));
            (0..4).map(move |k| edge(corners[k], corners[(k + 1) % 4]))
        });
        let lines = of(pair.collect());
        close(long(&lines), 16.0, 1e-9);
        assert!(away(&lines, (4.0, 0.0)) >= 2.0 - 1e-9);
        // Con tres, va del primero al que le queda más cerca, y así hasta volver: encierra
        // lo que hay entre ellos.
        let square = |x: f64| [(x, 0.0), (x + 2.0, 0.0), (x + 2.0, 2.0), (x, 2.0)].to_vec();
        let three = [
            square(-4.0),
            square(2.0),
            vec![(-1.0, -4.0), (1.0, -4.0), (0.0, -2.0)],
        ];
        let three = three.iter().flat_map(|ring| {
            let next = ring.iter().cycle().skip(1);
            ring.iter().zip(next).map(|(a, b)| edge(*a, *b))
        });
        let lines = of(three.collect());
        for p in [(-2.0, -1.0), (1.0, -1.0), (0.0, 0.0)] {
            assert!(away(&lines, p) <= 1e-9, "{p:?}: {}", away(&lines, p));
        }
        let (loops, between) = (18.0 + 20f64.sqrt(), 20f64.sqrt() + 8f64.sqrt() + 6.0);
        close(long(&lines), loops + between, 1e-9);
        // El lado que le falta a una polilínea sin cerrar es recto, diga lo que diga su
        // último vértice.
        let mut ring = PolylineEdge::new(Vec::new(), false);
        for (p, bulge) in [((0.0, 0.0), 0.0), ((8.0, 0.0), 0.0), ((8.0, 5.0), 0.9)] {
            ring.add_vertex(Vector2::new(p.0, p.1), bulge);
        }
        let lines = of(vec![BoundaryEdge::Polyline(ring)]);
        close(long(&lines), 13.0 + 89f64.sqrt(), 1e-9);
    }

    /// De una multilínea se leen las líneas de su estilo, con sus esquinas, sus
    /// cortes y sus tapas.
    #[test]
    fn a_multiline_is_the_lines_of_its_style() {
        let corner = [v3(0.0, 0.0), v3(10.0, 0.0), v3(10.0, 10.0)];
        let with = |change: &dyn Fn(&mut MLine, &mut MLineStyle)| {
            let mut doc = walls(vec![]);
            let mut style = MLineStyle::new("Muro 20");
            style.handle = doc.doc.allocate_handle();
            style.add_element(MLineStyleElement::new(0.1));
            style.add_element(MLineStyleElement::new(-0.1));
            let mut m = MLine::from_points(&corner);
            m.style_name = style.name.clone();
            m.style_handle = Some(style.handle);
            change(&mut m, &mut style);
            let handle = style.handle;
            doc.doc
                .objects
                .insert(handle, ObjectType::MLineStyle(style));
            add(&mut doc, on("MURO", EntityType::MLine(m)));
            seen(&doc)
        };
        let plain = with(&|_, _| {});
        close_all(extent(&plain), [0.0, -0.1, 10.1, 10.0], 1e-9);
        for p in [
            (9.9, 0.1),
            (10.1, -0.1),
            (5.0, 0.1),
            (9.9, 5.0),
            (0.0, -0.1),
        ] {
            assert!(away(&plain, p) <= 1e-9, "{p:?}");
        }
        close(long(&plain), 40.0, 1e-9);
        // Al doble de escala, y con la línea dada por el costado de arriba.
        let doubled = with(&|m, _| m.scale_factor = 2.0);
        close_all(extent(&doubled), [0.0, -0.2, 10.2, 10.0], 1e-9);
        let top = with(&|m, _| m.justification = MLineJustification::Top);
        close_all(extent(&top), [0.0, -0.2, 10.2, 10.0], 1e-9);
        // Sin su estilo en el dibujo (en una referencia externa no llega), con lo
        // que guarda el objeto.
        let orphan = with(&|m, style| {
            for v in &mut m.vertices {
                // En la esquina, la distancia se mide a lo largo del inglete.
                let corner = v.position.x == 10.0 && v.position.y == 0.0;
                let factor = if corner {
                    std::f64::consts::SQRT_2
                } else {
                    1.0
                };
                for (segment, offset) in v.segments.iter_mut().zip([0.3, -0.3]) {
                    segment.parameters = vec![offset * factor, 0.0];
                }
            }
            (m.style_handle, m.style_name) = (None, "Otro".into());
            style.name = "Perdido".into();
        });
        close_all(extent(&orphan), [0.0, -0.3, 10.3, 10.0], 1e-9);
        // Si guarda una sola línea, es una sola.
        let mut single = MLine::from_points(&corner[..2]);
        single.style_name = "Otro".into();
        for v in &mut single.vertices {
            v.segments[0].parameters = vec![0.4, 0.0];
        }
        let single = seen(&walls(vec![EntityType::MLine(single)]));
        close_all(extent(&single), [0.0, 0.4, 10.0, 0.4], 1e-9);
        // Sin estilo ni distancias, las dos del estilo corriente.
        let bare = MLine {
            style_name: "Otro".into(),
            ..MLine::from_points(&corner[..2])
        };
        let bare = seen(&walls(vec![EntityType::MLine(bare)]));
        close_all(extent(&bare), [0.0, -0.5, 10.0, 0.5], 1e-9);
        // Por su nombre, si está entre los del dibujo.
        let mut named = walls(vec![]);
        let mut style = MLineStyle::new("Muro 50");
        style.handle = named.doc.allocate_handle();
        style.add_element(MLineStyleElement::new(0.25));
        style.add_element(MLineStyleElement::new(-0.25));
        let styles = named.doc.header.acad_mlinestyle_dict_handle;
        let Some(ObjectType::Dictionary(styles)) = named.doc.objects.get_mut(&styles) else {
            panic!("los estilos del dibujo")
        };
        styles.add_entry("Muro 50", style.handle);
        named
            .doc
            .objects
            .insert(style.handle, ObjectType::MLineStyle(style));
        let mut m = MLine::from_points(&corner);
        m.style_name = "MURO 50".into();
        add(&mut named, on("MURO", EntityType::MLine(m)));
        close_all(extent(&seen(&named)), [0.0, -0.25, 10.25, 10.0], 1e-9);
        // Un portón: 4 m de muro, 2 de vano y el resto. En el vano no hay nada.
        let gate = with(&|m, _| {
            for (segment, offset) in m.vertices[0].segments.iter_mut().zip([0.1, -0.1]) {
                segment.parameters = vec![offset, 0.0, 4.0, 2.0];
            }
        });
        close(long(&gate), 36.0, 1e-9);
        assert!(away(&gate, (4.0, 0.1)) <= 1e-9 && away(&gate, (6.0, -0.1)) <= 1e-9);
        close(away(&gate, (5.0, 0.1)), 1.0, 1e-9);
        // Con relleno, el vano termina donde termina el relleno, aunque ahí no haya
        // línea; y donde se corta una línea sola, el relleno sigue a la vista.
        for (fill, single, [jamb, side]) in [
            (false, false, [false, false]),
            (true, false, [true, false]),
            (true, true, [false, true]),
        ] {
            let gate = with(&|m, style| {
                style.flags.fill_on = fill;
                m.vertices.truncate(2);
                m.rebuild_geometry();
                let segments = m.vertices[0].segments.iter_mut().zip([0.1, -0.1]);
                for (segment, offset) in segments.take(if single { 1 } else { 2 }) {
                    segment.parameters = vec![offset, 0.0, 4.0, 2.0];
                    segment.area_fill_parameters = if single { vec![] } else { vec![4.0, 6.0] };
                }
            });
            for (p, is_read) in [((4.0, 0.0), jamb), ((6.0, 0.0), jamb), ((5.0, 0.1), side)] {
                assert_eq!(away(&gate, p) <= 1e-9, is_read, "{fill} {single} {p:?}");
            }
        }
        // Con sus juntas a la vista, una línea cruza en cada esquina.
        let jointed = with(&|_, style| style.flags.display_joints = true);
        assert!(away(&jointed, (10.0, 0.0)) <= 1e-9);
        close(long(&jointed), 40.0 + 0.2 * 2f64.sqrt(), 1e-9);
        let closed = with(&|m, style| {
            style.flags.display_joints = true;
            m.close();
            m.rebuild_geometry();
        });
        for p in [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)] {
            assert!(away(&closed, p) <= 1e-9, "{p:?}: {}", away(&closed, p));
        }
        // Tapas: a escuadra al comienzo y redonda al final.
        let capped = with(&|_, style| {
            style.flags.start_square_cap = true;
            style.flags.end_round_cap = true;
        });
        assert!(away(&capped, (0.0, 0.0)) <= 1e-9);
        assert!(away(&capped, (10.0, 10.1)) <= 1e-9);
        close(long(&capped), 40.0 + 0.2 + 0.1 * PI, 1e-3);
        // Sin tapas si el objeto las esconde, pero un relleno termina igual.
        let hidden = |fill: bool| {
            with(&|m, style| {
                style.flags.start_square_cap = true;
                style.flags.end_round_cap = true;
                style.flags.fill_on = fill;
                m.flags |= MLineFlags::NO_START_CAPS | MLineFlags::NO_END_CAPS;
            })
        };
        close(long(&hidden(false)), 40.0, 1e-9);
        close(long(&hidden(true)), 40.4, 1e-9);
        // Las tapas de adentro unen cada línea con la que sigue.
        let inner = with(&|m, style| {
            style.add_element(MLineStyleElement::new(0.0));
            style.flags.end_inner_arcs_cap = true;
            m.vertices.iter_mut().for_each(|v| v.init_segments(3));
        });
        assert!(away(&inner, (10.05, 10.05)) <= 1e-9 && away(&inner, (9.95, 10.05)) <= 1e-9);
        // Las puntas, en el ángulo del estilo: a 45°, el costado izquierdo empieza
        // 0,1 m más adelante, y el derecho, 0,1 m más atrás.
        let slanted = with(&|_, style| style.start_angle = FRAC_PI_4);
        assert!(away(&slanted, (0.1, 0.1)) <= 1e-9 && away(&slanted, (-0.1, -0.1)) <= 1e-9);
        close(away(&slanted, (0.0, 0.1)), 0.1, 1e-9);
        // Cerrada, y dada por el costado de abajo.
        let ring = with(&|m, _| {
            m.justification = MLineJustification::Bottom;
            m.close();
            m.rebuild_geometry();
        });
        close_all(extent(&ring), [0.0, 0.0, 10.0, 10.0], 1e-9);
        assert!(away(&ring, (5.0, 5.0)) <= 1e-9, "la diagonal que la cierra");
    }

    /// El eje de un camino, como objeto civil de OCS, se lee entero, con sus curvas; si
    /// la biblioteca del dibujo no lo resuelve, se dice.
    #[test]
    fn a_civil_alignment_is_read() {
        use codec::classes::civil::create::{add_alignment_with_curves, VertexCurve};
        let mut doc = walls(vec![]);
        state(&mut doc, "MURO", false, false);
        let corners = [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0)];
        let corners = corners.map(|(x, y)| Vector2::new(x, y));
        let curve = [VertexCurve::Arc(20.0)];
        let layer = Some("MURO");
        let h = add_alignment_with_curves(&mut doc.doc, "Eje", &corners, &curve, layer).unwrap();
        let r = read_in(&doc, &["MURO"]);
        assert_eq!((r.unread, r.missing.len()), (0, 0));
        let bend = 20.0 * (1.0 - 0.5f64.sqrt());
        for p in [
            (0.0, 0.0),
            (50.0, 0.0),
            (100.0 - bend, bend),
            (100.0, 60.0),
            (100.0, 100.0),
        ] {
            assert!(away(&r.lines, p) <= 1e-6, "{p:?}: {}", away(&r.lines, p));
        }
        close(long(&r.lines), 160.0 + 10.0 * PI, 1e-2);
        let Some(EntityType::Extended(e)) = doc.doc.get_entity_mut(h) else {
            panic!("la alineación")
        };
        let codec::entities::ExtendedEntityData::Arch(data) = &mut e.data else {
            panic!("la alineación")
        };
        data.raw_dwg_data = None;
        assert_eq!(read_in(&doc, &["MURO"]).unread, 1);
    }

    /// Una recta sin fin se lee por donde cruza la zona.
    #[test]
    fn endless_lines_are_cut_to_the_zone() {
        let zone = [0.0, 0.0, 100.0, 60.0];
        let of = |entity: EntityType| {
            let doc = walls(vec![entity]);
            read(&doc.doc, &["MURO".to_string()], 1.0, zone).lines
        };
        let across = of(EntityType::XLine(XLine::new(v3(500.0, 20.0), v3(1.0, 0.0))));
        close_all(extent(&across), [0.0, 20.0, 100.0, 20.0], 1e-9);
        let up = of(EntityType::Ray(Ray::new(v3(50.0, 30.0), v3(0.0, 1.0))));
        close_all(extent(&up), [50.0, 30.0, 50.0, 60.0], 1e-9);
        assert!(of(EntityType::Ray(Ray::new(v3(50.0, 61.0), v3(0.0, 1.0)))).is_empty());
        let slanted = of(EntityType::XLine(XLine::new(v3(0.0, 0.0), v3(1.0, 1.0))));
        close_all(extent(&slanted), [0.0, 0.0, 60.0, 60.0], 1e-9);
    }

    // --- Las curvas ---

    /// Ninguna curva pasa más lejos de sus rectos que el radio que llevan, medio
    /// milímetro a lo más, y no se parte en más de los que hacen falta.
    #[test]
    fn a_curve_stays_within_the_radius_of_its_chords() {
        for radius in [0.31, 1.0, 10.0, 500.0, 20_000.0] {
            let lines = seen(&walls(vec![circle((3.0, -2.0), radius)]));
            let mut parts = 0;
            for o in &lines {
                assert!(o.radius <= CHORD + 1e-12, "{radius}: {}", o.radius);
                for w in o.points.windows(2) {
                    let middle = ((w[0].0 + w[1].0) / 2.0, (w[0].1 + w[1].1) / 2.0);
                    let sagitta = radius - (middle.0 - 3.0).hypot(middle.1 + 2.0);
                    assert!(
                        sagitta <= o.radius + 1e-9,
                        "{radius}: {sagitta} > {}",
                        o.radius
                    );
                    parts += 1;
                }
            }
            let enough = TAU * (radius / (8.0 * CHORD)).sqrt();
            assert!(
                parts > 3 && f64::from(parts) < 1.2 * enough + 4.0,
                "{radius}: {parts}"
            );
        }
        let ellipse = Ellipse::from_center_axes(v3(0.0, 0.0), v3(60.0, 80.0), 0.03);
        let lines = seen(&walls(vec![EntityType::Ellipse(ellipse)]));
        for k in 0..20_000 {
            let (sin, cos) = (TAU * f64::from(k) / 20_000.0).sin_cos();
            let p = (60.0 * cos - 2.4 * sin, 80.0 * cos + 1.8 * sin);
            assert!(away(&lines, p) <= 1e-9, "{k}: {}", away(&lines, p));
        }
        assert!(lines.iter().all(|o| o.radius <= CHORD + 1e-12));
    }

    /// Una spline cualquiera, también con inflexiones y con pesos, queda a menos
    /// del radio de sus rectos. Se compara con los puntos que recorre Seguir línea.
    #[test]
    fn a_spline_stays_within_the_radius_of_its_chords() {
        let mut dice = Dice(20_261_224);
        for round in 0..40 {
            let degree = 2 + round % 4;
            let n = degree + 1 + round / 4;
            let inner = n - degree - 1;
            let mut knots = vec![0.0; degree + 1];
            knots.extend((1..=inner).map(|k| k as f64));
            knots.extend(vec![inner as f64 + 1.0; degree + 1]);
            let spline = Spline {
                degree: degree as i32,
                knots,
                control_points: (0..n)
                    .map(|_| v3(dice.roll(-30.0, 30.0), dice.roll(-30.0, 30.0)))
                    .collect(),
                weights: match round % 3 {
                    0 => Vec::new(),
                    _ => (0..n).map(|_| dice.roll(0.5, 3.0)).collect(),
                },
                ..Spline::new()
            };
            let entity = EntityType::Spline(spline);
            let truth = courses(&entity, 0.01).remove(0).run.points;
            let lines = seen(&walls(vec![entity]));
            let parts: usize = lines.iter().map(|o| o.points.len() - 1).sum();
            assert!(lines.iter().all(|o| o.radius <= CHORD + 1e-9));
            assert!(parts < 3_000, "{round}: {parts}");
            for p in truth.iter().step_by(7) {
                let far = away(&lines, (p[0], p[1]));
                assert!(far <= 1e-7, "{round}: {far}");
            }
        }
        // Un peso grande la lleva casi hasta su punto de control, y ahí dobla de golpe.
        for (degree, heavy, weight) in [(3, 1, 1000.0), (5, 2, 10.0), (9, 2, 1000.0)] {
            let controls = (0..=degree).map(|k| v3(f64::from(10 * k), f64::from(30 * (k % 2))));
            let mut spline = Spline::from_control_points(degree, controls.collect());
            spline.weights = vec![1.0; degree as usize + 1];
            spline.weights[heavy] = weight;
            let entity = EntityType::Spline(spline);
            let truth = courses(&entity, 0.001).remove(0).run.points;
            let lines = seen(&walls(vec![entity]));
            let far = truth.iter().step_by(5).map(|p| away(&lines, (p[0], p[1])));
            let far = far.fold(0.0, f64::max);
            assert!(far <= 1e-7, "grado {degree}, peso {weight}: {far}");
        }
    }

    /// Una spline de ajuste con tolerancia pasa cerca de sus puntos, y no por ellos:
    /// OCS se aparta hasta esa tolerancia de la curva que se lee, y su radio lo dice.
    #[test]
    fn a_spline_with_a_tolerance_says_how_far_it_strays() {
        let points = [(0.0, 0.0), (10.0, 3.0), (20.0, 0.0), (30.0, 3.0)].map(|p| v3(p.0, p.1));
        let radius = |tolerance: f64, periodic: bool, scale: f64| {
            let mut s = Spline {
                fit_points: points.to_vec(),
                fit_tolerance: tolerance,
                ..Spline::new()
            };
            s.flags.periodic = periodic;
            let mut doc = walls(vec![]);
            block(&mut doc, "CURVA", vec![on("0", EntityType::Spline(s))]);
            let i = insert("CURVA", "MURO", (0.0, 0.0)).with_scale(scale, 1.0, 1.0);
            add(&mut doc, EntityType::Insert(i));
            let lines = seen(&doc);
            assert_eq!(lines.len(), 1);
            lines[0].radius
        };
        close(radius(0.0, false, 1.0), CHORD, 1e-12);
        assert!((0.2 + CHORD..0.3).contains(&radius(0.2, false, 1.0)));
        assert!((0.6 + CHORD..0.7).contains(&radius(0.2, false, 3.0)));
        // En una periódica OCS no la usa.
        close(radius(0.2, true, 1.0), CHORD, 1e-12);
    }

    /// La flecha se mide en el plano y en metros: da igual que el objeto esté en un
    /// bloque mil veces más chico, o estirado.
    #[test]
    fn the_scale_of_the_block_counts_for_the_chords() {
        let mut doc = walls(vec![]);
        block(
            &mut doc,
            "MINIATURA",
            vec![on("0", circle((0.0, 0.0), 0.01))],
        );
        for (scale, reach) in [
            ((1000.0, 1000.0), (10.0, 10.0)),
            ((1000.0, 50.0), (10.0, 0.5)),
        ] {
            let mut doc = FakeDoc {
                doc: doc.doc.clone(),
                ..FakeDoc::default()
            };
            let i = insert("MINIATURA", "MURO", (0.0, 0.0)).with_scale(scale.0, scale.1, 1.0);
            add(&mut doc, EntityType::Insert(i));
            let lines = seen(&doc);
            assert!(lines
                .iter()
                .all(|o| o.points.len() > 20 && o.radius <= CHORD + 1e-12));
            for k in 0..5_000 {
                let (sin, cos) = (TAU * f64::from(k) / 5_000.0).sin_cos();
                let far = away(&lines, (reach.0 * cos, reach.1 * sin));
                assert!(far <= 1e-9, "{scale:?}: {far}");
            }
        }
    }

    /// Un poste es un punto con su radio, exacto. Un círculo donde cabe una rueda
    /// es una línea, no un disco: el vehículo puede estar dentro.
    #[test]
    fn a_post_is_a_point_with_its_radius() {
        let post = |x: f64, y: f64, radius: f64| Obstacle {
            points: vec![(x, y)],
            radius,
        };
        let doc = walls(vec![circle((5.0, 6.0), 0.1)]);
        assert_eq!(seen(&doc), [post(5.0, 6.0, 0.1)]);
        let whole = EntityType::Arc(arc((5.0, 6.0), 0.1, 0.0, TAU));
        assert_eq!(seen(&walls(vec![whole])), [post(5.0, 6.0, 0.1)]);
        let round = Ellipse::from_center_axes(v3(5.0, 6.0), v3(0.0, 0.1), 1.0);
        let round = seen(&walls(vec![EntityType::Ellipse(round)]));
        assert_eq!(round[0].points, [(5.0, 6.0)]);
        // Dentro de un bloque: al doble y reflejado sigue siendo redondo.
        let mut doc = walls(vec![]);
        block(&mut doc, "POSTE", vec![on("0", circle((1.0, 0.0), 0.1))]);
        let placed = |scale: (f64, f64)| {
            let mut doc = FakeDoc {
                doc: doc.doc.clone(),
                ..FakeDoc::default()
            };
            let i = insert("POSTE", "MURO", (100.0, 0.0)).with_scale(scale.0, scale.1, 1.0);
            add(&mut doc, EntityType::Insert(i));
            seen(&doc)
        };
        let doubled = placed((-2.0, 2.0));
        assert_eq!(doubled.len(), 1);
        close_all(
            [doubled[0].points[0].0, doubled[0].points[0].1],
            [98.0, 0.0],
            1e-12,
        );
        assert_eq!(doubled[0].points.len(), 1);
        close(doubled[0].radius, 0.2, 1e-12);
        // Estirado, no: es una elipse.
        let oval = placed((1.0, 3.0));
        assert!(oval[0].points.len() > 4);
        close_all(extent(&oval), [100.9, -0.3, 101.1, 0.3], CHORD);
        // Justo en el límite, aunque el redondeo lo pase.
        block(
            &mut doc,
            "COLUMNA",
            vec![on("COLUMNA", circle((0.0, 0.0), 0.15))],
        );
        for k in 0..40 {
            let i = insert("COLUMNA", "0", (f64::from(k), 0.0)).with_uniform_scale(2.0);
            add(
                &mut doc,
                EntityType::Insert(i.with_rotation(0.1 * f64::from(k))),
            );
        }
        let columns = read_in(&doc, &["COLUMNA"]).lines;
        assert!(columns.len() == 40 && columns.iter().all(|o| o.points.len() == 1));
        let island = seen(&walls(vec![circle((0.0, 0.0), 0.5)]));
        assert!(island[0].points.len() > 4 && away(&island, (0.0, 0.0)) > 0.4);
    }

    /// También lo es el círculo de un relleno, y el que hace una polilínea, con ancho o sin
    /// él: un bolardo suele venir como un círculo con su relleno, y es uno solo.
    #[test]
    fn a_round_fill_and_a_round_polyline_are_posts() {
        let at = |x: f64, y: f64| Vector2::new(x, y);
        let filled = |edges: Vec<BoundaryEdge>| {
            let (mut hatch, mut path) = (Hatch::new(), BoundaryPath::external());
            edges.into_iter().for_each(|edge| path.add_edge(edge));
            hatch.paths.push(path);
            EntityType::Hatch(Box::new(hatch))
        };
        let around = |from: f64, to: f64| {
            BoundaryEdge::CircularArc(CircularArcEdge {
                center: at(5.0, 6.0),
                radius: 0.1,
                start_angle: from,
                end_angle: to,
                counter_clockwise: true,
            })
        };
        let mut bulged = PolylineEdge::new(Vec::new(), true);
        for x in [4.9, 5.1] {
            bulged.add_vertex(at(x, 6.0), 1.0);
        }
        let ends = |half: f64| polyline(&[(5.0 - half, 6.0, 1.0), (5.0 + half, 6.0, 1.0)], true);
        let wide = |half: f64, width: f64| {
            let mut dot = ends(half);
            dot.constant_width = width;
            EntityType::LwPolyline(dot)
        };
        for (what, entity) in [
            ("un relleno", filled(vec![around(0.0, TAU)])),
            (
                "un relleno en dos arcos",
                filled(vec![around(0.0, 2.0), around(2.0, TAU)]),
            ),
            (
                "un relleno con una polilínea",
                filled(vec![BoundaryEdge::Polyline(bulged)]),
            ),
            ("una polilínea", EntityType::LwPolyline(ends(0.1))),
            ("un punto relleno", wide(0.05, 0.1)),
            ("un anillo", wide(0.08, 0.04)),
        ] {
            let lines = seen(&walls(vec![entity]));
            assert_eq!(lines.len(), 1, "{what}: {lines:?}");
            assert_eq!(lines[0].points.len(), 1, "{what}: {lines:?}");
            let (x, y) = lines[0].points[0];
            close_all([x, y, lines[0].radius], [5.0, 6.0, 0.1], 1e-9);
        }
        // Lo que no da la vuelta entera, o no es redondo, sigue siendo una línea.
        let straight = |a: Point, b: Point| {
            BoundaryEdge::Line(LineEdge {
                start: at(a.0, a.1),
                end: at(b.0, b.1),
            })
        };
        let half = filled(vec![around(0.0, PI), straight((4.9, 6.0), (5.1, 6.0))]);
        let corners = [(4.9, 5.9), (5.1, 5.9), (5.1, 6.1), (4.9, 6.1)];
        let square = (0..4).map(|k| straight(corners[k], corners[(k + 1) % 4]));
        let bent = polyline(&[(4.9, 6.0, 1.0), (5.1, 6.0, 0.8)], true);
        for (what, entity) in [
            ("medio círculo", half),
            ("un cuadrado", filled(square.collect())),
            ("un óvalo", EntityType::LwPolyline(bent)),
            ("uno abierto", {
                EntityType::LwPolyline(polyline(&[(4.9, 6.0, 1.0), (5.1, 6.0, 0.0)], false))
            }),
            ("uno grande", EntityType::LwPolyline(ends(0.31))),
        ] {
            let lines = seen(&walls(vec![entity]));
            let all = lines.iter().all(|o| o.points.len() > 1);
            assert!(!lines.is_empty() && all, "{what}: {lines:?}");
        }
    }

    // --- El ancho de las polilíneas ---

    /// Una polilínea con ancho es la franja que se ve: sus costados, sus puntas a
    /// escuadra y sus esquinas en punta.
    #[test]
    fn a_wide_polyline_is_its_band() {
        let mut wall = polyline(
            &[(0.0, 0.0, 0.0), (10.0, 0.0, 0.0), (10.0, 10.0, 0.0)],
            false,
        );
        wall.constant_width = 0.2;
        let mut heavy = Polyline2D::new();
        for v in &wall.vertices {
            heavy.add_vertex(Vertex2D::new(v3(v.location.x, v.location.y)));
        }
        (heavy.start_width, heavy.end_width) = (0.2, 0.2);
        for entity in [
            EntityType::LwPolyline(wall.clone()),
            EntityType::Polyline2D(heavy),
        ] {
            let lines = seen(&walls(vec![entity]));
            for p in [
                (0.0, 0.1),
                (0.0, -0.1),
                (10.1, -0.1),
                (9.9, 0.1),
                (10.1, 10.0),
                (9.9, 10.0),
            ] {
                assert!(away(&lines, p) <= 1e-9, "{p:?}: {}", away(&lines, p));
            }
            close_all(extent(&lines), [0.0, -0.1, 10.1, 10.0], 1e-9);
            // La punta termina a escuadra: 0,3 m más allá quedan 0,3 m.
            close(away(&lines, (-0.3, 0.0)), 0.3, 1e-9);
            close(long(&lines), 40.4, 1e-9);
        }
        // Cerrada, las cuatro esquinas van en punta y no hay puntas.
        let mut ring = polyline(
            &[
                (0.0, 0.0, 0.0),
                (10.0, 0.0, 0.0),
                (10.0, 10.0, 0.0),
                (0.0, 10.0, 0.0),
            ],
            true,
        );
        ring.constant_width = 0.2;
        let lines = seen(&walls(vec![EntityType::LwPolyline(ring)]));
        close_all(extent(&lines), [-0.1, -0.1, 10.1, 10.1], 1e-9);
        assert!(away(&lines, (9.9, 9.9)) <= 1e-9);
        close(long(&lines), 80.0, 1e-9);
        // Una esquina muy cerrada no lleva punta: se alargaría 4 m.
        let mut fold = polyline(&[(0.0, 0.0, 0.0), (10.0, 0.0, 0.0), (0.0, 0.5, 0.0)], false);
        fold.constant_width = 0.2;
        let lines = seen(&walls(vec![EntityType::LwPolyline(fold)]));
        close(extent(&lines)[2], 10.005, 1e-3);
        assert!(away(&lines, (10.0, 0.0)) <= 1e-9, "la tapa de cada tramo");
        // Entre dos anchos distintos tampoco: cada tramo termina a escuadra.
        let mut step = polyline(
            &[(0.0, 0.0, 0.0), (10.0, 0.0, 0.0), (10.0, 10.0, 0.0)],
            false,
        );
        for (v, width) in step.vertices.iter_mut().zip([0.2, 0.6]) {
            (v.start_width, v.end_width) = (width, width);
        }
        let lines = seen(&walls(vec![EntityType::LwPolyline(step)]));
        for p in [(10.0, -0.1), (10.0, 0.1), (10.3, 0.0), (9.7, 0.0)] {
            assert!(away(&lines, p) <= 1e-9, "{p:?}: {}", away(&lines, p));
        }
        // Un arco: sus dos costados.
        let mut bend = polyline(&[(0.0, 0.0, 1.0), (20.0, 0.0, 0.0)], false);
        bend.constant_width = 1.0;
        let lines = seen(&walls(vec![EntityType::LwPolyline(bend)]));
        assert!(away(&lines, (10.0, -10.5)) <= 1e-9 && away(&lines, (10.0, -9.5)) <= 1e-9);
        close(long(&lines), 20.0 * PI + 2.0, 0.01);
        // Junto a un arco no hay punta: OCS cierra la muesca con un bisel. Los costados
        // del arco no cambian.
        let (bulge, middle, k) = ((PI / 8.0).tan(), 200f64.sqrt(), 0.1 * 0.5f64.sqrt());
        for (from, bevel, tip) in [
            (0.0, (10.0 + k, -k), (PI / 8.0).tan()),
            (20.0, (10.0 - k, k), -(3.0 * PI / 8.0).tan()),
        ] {
            let corner = [(from, 0.0, 0.0), (10.0, 0.0, bulge), (10.0, 20.0, 0.0)];
            let mut corner = polyline(&corner, false);
            corner.constant_width = 0.2;
            let lines = seen(&walls(vec![EntityType::LwPolyline(corner)]));
            for p in [
                ((10.0 + bevel.0) / 2.0, (bevel.1 - 0.1) / 2.0),
                (middle + 0.1, 10.0),
                (middle - 0.1, 10.0),
            ] {
                assert!(away(&lines, p) <= 1e-9, "{p:?}: {}", away(&lines, p));
            }
            let tip = (10.0 + 0.1 * tip, -0.1);
            assert!(away(&lines, tip) > 0.015, "{tip:?}: {}", away(&lines, tip));
        }
        // Un punto relleno (DONUT): un disco de 0,5 m de radio.
        let mut dot = polyline(&[(-0.25, 0.0, 1.0), (0.25, 0.0, 1.0)], true);
        dot.constant_width = 0.5;
        let lines = seen(&walls(vec![EntityType::LwPolyline(dot)]));
        for p in [(0.5, 0.0), (0.0, 0.5), (-0.5, 0.0), (0.0, -0.5)] {
            assert!(away(&lines, p) <= 1e-9, "{p:?}: {}", away(&lines, p));
        }
        close_all(extent(&lines), [-0.5, -0.5, 0.5, 0.5], CHORD);
    }

    /// El ancho puede cambiar en cada tramo: la punta de una flecha no engorda su
    /// astil. Y crece con la escala del bloque.
    #[test]
    fn each_piece_of_a_polyline_has_its_own_width() {
        let mut arrow = polyline(&[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (2.0, 0.0, 0.0)], false);
        arrow.vertices[1].start_width = 0.4;
        let mut doc = walls(vec![EntityType::LwPolyline(arrow.clone())]);
        let lines = seen(&doc);
        for p in [(0.5, 0.0), (1.0, 0.2), (1.0, -0.2), (1.5, 0.1), (2.0, 0.0)] {
            assert!(away(&lines, p) <= 1e-9, "{p:?}: {}", away(&lines, p));
        }
        close(away(&lines, (0.5, 0.1)), 0.1, 1e-9);
        // El astil, de ida y vuelta; la punta, su base y sus dos costados.
        close(long(&lines), 2.0 + 0.4 + 2.0 * 1.04f64.sqrt(), 1e-9);
        block(
            &mut doc,
            "FLECHA",
            vec![on("PUNTA", EntityType::LwPolyline(arrow))],
        );
        let i = insert("FLECHA", "0", (0.0, 0.0)).with_scale(3.0, 3.0, 3.0);
        add(&mut doc, EntityType::Insert(i));
        let lines = read_in(&doc, &["PUNTA"]).lines;
        assert!(away(&lines, (3.0, 0.6)) <= 1e-9 && away(&lines, (6.0, 0.0)) <= 1e-9);
        // Un arco que se afina de 1 m a nada.
        let mut horn = polyline(&[(0.0, 0.0, 1.0), (20.0, 0.0, 0.0)], false);
        horn.vertices[0].start_width = 1.0;
        let lines = seen(&walls(vec![EntityType::LwPolyline(horn)]));
        for k in 0..=1000 {
            let t = f64::from(k) / 1000.0;
            let (sin, cos) = (PI * (1.0 + t)).sin_cos();
            for side in [-1.0, 1.0] {
                let r = 10.0 + side * 0.5 * (1.0 - t);
                let far = away(&lines, (10.0 + r * cos, r * sin));
                assert!(far <= 1e-9, "{t}: {far}");
            }
        }
    }

    /// Una polilínea antigua muestra los vértices y los anchos que dibuja OCS.
    #[test]
    fn a_heavy_polyline_shows_what_ocs_draws() {
        let heavy = |flags: &[u8], points: &[Point]| {
            let mut p = Polyline2D::new();
            for (flags, at) in flags.iter().zip(points) {
                let mut v = Vertex2D::new(v3(at.0, at.1));
                v.flags = VertexFlags::from_bits(*flags);
                p.add_vertex(v);
            }
            p
        };
        let long_of = |entity: EntityType| long(&seen(&walls(vec![entity])));
        let points = [(0.0, 9.0), (0.0, 0.0), (5.0, 0.0), (9.0, 0.0)];
        // El polígono de control no se ve si están los vértices que calculó quien la
        // suavizó; con otros que no son de una curva, sí.
        let smoothed = heavy(&[16, 8, 8, 8], &points);
        close(long_of(EntityType::Polyline2D(smoothed)), 9.0, 1e-9);
        let unsure = heavy(&[16, 0, 0, 0], &points);
        close(long_of(EntityType::Polyline2D(unsure)), 18.0, 1e-9);
        // En el espacio, los de la curva son los únicos que se ven, si hay alguno.
        for (flags, length) in [
            ([48, 40, 40, 40], 9.0),
            ([32, 40, 40, 40], 9.0),
            ([32; 4], 18.0),
        ] {
            let mut p = Polyline3D::from_points(points.map(|p| v3(p.0, p.1)).to_vec());
            for (v, flags) in p.vertices.iter_mut().zip(flags) {
                v.flags = flags;
            }
            close(long_of(EntityType::Polyline3D(p)), length, 1e-9);
        }
        // Una punta sin ancho propio tiene el de la polilínea.
        let mut wide = heavy(&[0; 2], &[(0.0, 0.0), (10.0, 0.0)]);
        (wide.start_width, wide.end_width) = (0.6, 0.6);
        wide.vertices[0].end_width = 1.2;
        let lines = seen(&walls(vec![EntityType::Polyline2D(wide)]));
        for p in [(0.0, 0.3), (0.0, -0.3), (10.0, 0.6), (10.0, -0.6)] {
            assert!(away(&lines, p) <= 1e-9, "{p:?}: {}", away(&lines, p));
        }
    }

    // --- Lo que se ve ---

    /// No cuentan las otras capas, lo oculto, lo que está en el papel, la definición
    /// de un bloque sin insertar ni lo que dibuja Steerline.
    #[test]
    fn only_what_is_seen_counts() {
        let mut doc = walls(vec![line((0.0, 0.0), (1.0, 0.0))]);
        add(&mut doc, on("OTRA", line((0.0, 1.0), (1.0, 1.0))));
        let mut hidden = on("MURO", line((0.0, 2.0), (1.0, 2.0)));
        hidden.common_mut().invisible = true;
        add(&mut doc, hidden);
        // La geometría de construcción de un bloque solo se ve al editarlo.
        let mut scaffold = on("MURO", line((0.0, 6.0), (1.0, 6.0)));
        let mark = codec::xdata::ExtendedDataRecord::new("OCS_BLOCK_CONSTRUCTION");
        scaffold.common_mut().extended_data.add_record(mark);
        add(&mut doc, scaffold);
        let mut sheet = on("MURO", line((0.0, 3.0), (1.0, 3.0)));
        sheet.common_mut().owner_handle = doc.doc.header.paper_space_block_handle;
        add(&mut doc, sheet);
        block(
            &mut doc,
            "SUELTO",
            vec![on("MURO", line((0.0, 4.0), (1.0, 4.0)))],
        );
        let mut own = line((0.0, 5.0), (1.0, 5.0));
        crate::draw::tag(own.common_mut(), "MURO", Color::ByLayer, "T1");
        add(&mut doc, own.clone());
        reference(&mut doc, "PLANO", vec![own]);
        add(
            &mut doc,
            EntityType::Insert(insert("PLANO", "MURO", (0.0, 0.0))),
        );
        assert_eq!(rows(&doc, "MURO"), [0]);
        // El nombre de una capa no distingue mayúsculas, ni en lo elegido ni en el
        // dibujo.
        assert_eq!(rows(&doc, "muro"), [0]);
        let other = add(&mut doc, on("mUrO", line((0.0, 7.0), (1.0, 7.0))));
        assert_eq!(rows(&doc, "MURO"), [0, 7]);
        doc.doc.remove_entity(other);
        for (off, frozen) in [(true, false), (false, true), (true, true)] {
            state(&mut doc, "MURO", off, frozen);
            assert!(seen(&doc).is_empty(), "{off} {frozen}");
        }
        state(&mut doc, "MURO", false, false);
        assert_eq!(rows(&doc, "MURO"), [0]);
    }

    /// Con el relleno apagado (FILLMODE), un sombreado no se ve; de lo demás que se
    /// rellena queda su contorno.
    #[test]
    fn without_fill_a_hatch_is_not_seen() {
        let mut h = Hatch::new();
        let mut path = BoundaryPath::external();
        let ring = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)].map(|p| Vector2::new(p.0, p.1));
        path.add_edge(BoundaryEdge::Polyline(PolylineEdge::new(
            ring.to_vec(),
            true,
        )));
        h.paths.push(path);
        let mut doc = walls(vec![]);
        add(&mut doc, on("VEREDA", EntityType::Hatch(Box::new(h))));
        let mut wall = polyline(&[(0.0, 0.0, 0.0), (10.0, 0.0, 0.0)], false);
        wall.constant_width = 0.2;
        add(&mut doc, on("MURO", EntityType::LwPolyline(wall)));
        let solid = Solid::triangle(v3(0.0, 5.0), v3(3.0, 5.0), v3(3.0, 9.0));
        add(&mut doc, on("MURO", EntityType::Solid(solid)));
        assert_eq!(layers(&doc.doc), ["MURO", "VEREDA"]);
        let before = seen(&doc);
        close(long(&before), 20.4 + 12.0, 1e-9);
        doc.doc.header.fill_mode = false;
        assert_eq!(layers(&doc.doc), ["MURO"]);
        assert_eq!(seen(&doc), before);
        let r = read_in(&doc, &["VEREDA"]);
        assert_eq!((r.lines.len(), r.unread), (0, 0));
        assert_eq!(r.missing, ["VEREDA"]);
    }

    /// Lo dibujado en la capa 0 de un bloque se ve en la capa de su inserción, y en
    /// la de la que lo contiene si esa también está en la 0.
    #[test]
    fn layer_zero_takes_the_layer_of_the_insertion() {
        let mut doc = walls(vec![]);
        let row = |layer: &str, y: f64| on(layer, line((0.0, y), (1.0, y)));
        block(
            &mut doc,
            "DENTRO",
            vec![
                row("0", 0.0),
                row("MURO", 1.0),
                row("OTRA", 2.0),
                row("REF|0", 3.0),
            ],
        );
        block(
            &mut doc,
            "FUERA",
            vec![
                EntityType::Insert(insert("DENTRO", "0", (0.0, 10.0))),
                EntityType::Insert(insert("DENTRO", "OTRA", (0.0, 20.0))),
            ],
        );
        let with = |name: &str, layer: &str, off: &[&str], frozen: &[&str]| {
            let mut doc = FakeDoc {
                doc: doc.doc.clone(),
                ..FakeDoc::default()
            };
            off.iter().for_each(|l| state(&mut doc, l, true, false));
            frozen.iter().for_each(|l| state(&mut doc, l, false, true));
            add(
                &mut doc,
                EntityType::Insert(insert(name, layer, (0.0, 0.0))),
            );
            [rows(&doc, "MURO"), rows(&doc, "OTRA"), rows(&doc, "0")]
        };
        let none: Vec<i64> = Vec::new();
        assert_eq!(
            with("DENTRO", "MURO", &[], &[]),
            [vec![0, 1, 3], vec![2], none.clone()]
        );
        assert_eq!(
            with("DENTRO", "OTRA", &[], &[]),
            [vec![1], vec![0, 2, 3], none.clone()]
        );
        assert_eq!(
            with("DENTRO", "0", &[], &[]),
            [vec![1], vec![2], vec![0, 3]]
        );
        assert_eq!(
            with("FUERA", "MURO", &[], &[]),
            [vec![10, 11, 13, 21], vec![12, 20, 22, 23], none.clone()]
        );
        // Una inserción en una capa apagada muestra lo que tenga en otras; en una
        // congelada, nada.
        assert_eq!(
            with("DENTRO", "OTRA", &["OTRA"], &[]),
            [vec![1], none.clone(), none.clone()]
        );
        assert_eq!(
            with("DENTRO", "OTRA", &[], &["OTRA"]),
            [none.clone(), none.clone(), none.clone()]
        );
        assert_eq!(
            with("FUERA", "MURO", &["MURO"], &[]),
            [none.clone(), vec![12, 20, 22, 23], none.clone()]
        );
        // La 0 apagada o congelada no esconde lo que se ve en otra capa.
        assert_eq!(
            with("DENTRO", "MURO", &["0"], &[]),
            [vec![0, 1, 3], vec![2], none.clone()]
        );
        assert_eq!(with("FUERA", "MURO", &[], &["0"])[0], [10, 11, 13, 21]);
        assert_eq!(
            with("DENTRO", "0", &["0"], &[]),
            [vec![1], vec![2], none.clone()]
        );
        assert_eq!(
            with("DENTRO", "0", &[], &["0"]),
            [none.clone(), none.clone(), none]
        );
    }

    /// Un bloque dinámico se inserta por su bloque ya evaluado: lo que su estado
    /// esconde viene invisible, o en una capa apagada y congelada.
    #[test]
    fn a_dynamic_block_shows_its_state() {
        let mut doc = walls(vec![]);
        state(&mut doc, "*SUPPRESS", true, true);
        let mut other = on("MURO", line((0.0, 1.0), (1.0, 1.0)));
        other.common_mut().invisible = true;
        block_as(
            &mut doc,
            "*U2",
            vec![
                on("MURO", line((0.0, 0.0), (1.0, 0.0))),
                other,
                on("*SUPPRESS", line((0.0, 2.0), (1.0, 2.0))),
                on("0", line((0.0, 3.0), (1.0, 3.0))),
            ],
            |record| record.flags.anonymous = true,
        );
        add(
            &mut doc,
            EntityType::Insert(insert("*U2", "MURO", (0.0, 0.0))),
        );
        assert_eq!(rows(&doc, "MURO"), [0, 3]);
    }

    // --- Los bloques ---

    /// El punto `p` de un bloque de base `base`, donde lo pone `i`, calculado aparte:
    /// sin las matrices de la biblioteca del dibujo.
    fn by_hand(i: &Insert, base: Vector3, p: [f64; 3]) -> [f64; 3] {
        let cross = |a: [f64; 3], b: [f64; 3]| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let unit = |v: [f64; 3]| {
            let size = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            v.map(|c| c / size)
        };
        let q = [
            (p[0] - base.x) * i.x_scale(),
            (p[1] - base.y) * i.y_scale(),
            (p[2] - base.z) * i.z_scale(),
        ];
        let (sin, cos) = i.rotation.sin_cos();
        let q = [
            q[0] * cos - q[1] * sin + i.insert_point.x,
            q[0] * sin + q[1] * cos + i.insert_point.y,
            q[2] + i.insert_point.z,
        ];
        let n = unit([i.normal.x, i.normal.y, i.normal.z]);
        let near_z = n[0].abs() < 1.0 / 64.0 && n[1].abs() < 1.0 / 64.0;
        let x = unit(cross(
            if near_z {
                [0.0, 1.0, 0.0]
            } else {
                [0.0, 0.0, 1.0]
            },
            n,
        ));
        let y = cross(n, x);
        std::array::from_fn(|k| x[k] * q[0] + y[k] * q[1] + n[k] * q[2])
    }

    /// Tres bloques uno dentro de otro, girados, estirados, reflejados e inclinados
    /// al azar: cada curva se lee donde la pone la cuenta hecha a mano.
    #[test]
    fn nested_blocks_are_read_where_they_are() {
        let mut dice = Dice(19_730_607);
        let bulged = [(0.0, 0.0, 0.4), (6.0, 1.0, -0.7), (8.0, 6.0, 0.0)];
        let curve = [(0.0, 0.0), (5.0, 9.0), (9.0, -6.0), (12.0, 3.0)];
        for round in 0..24 {
            let mut flipped = arc((2.0, 1.0), 4.0, 0.3, 4.1);
            flipped.normal = Vector3::new(0.0, 0.0, -1.0);
            flipped.center.z = 1.5;
            let mut oval = Ellipse::from_center_axes(v3(1.0, 1.0), v3(3.0, 4.0), 0.4);
            (oval.start_parameter, oval.end_parameter) = (1.0, 5.0);
            let shapes = vec![
                line((0.0, 0.0), (7.0, 3.0)),
                EntityType::Arc(flipped),
                circle((1.0, -2.0), 5.0),
                EntityType::Ellipse(oval),
                EntityType::LwPolyline(polyline(&bulged, false)),
                EntityType::Spline(bezier(curve)),
            ];
            let mut doc = walls(vec![]);
            let mut placed: Vec<(Insert, Vector3)> = Vec::new();
            let mut members: Vec<EntityType> = shapes.into_iter().map(|e| on("0", e)).collect();
            for depth in 0..3 {
                let base = Vector3::new(
                    dice.roll(-9.0, 9.0),
                    dice.roll(-9.0, 9.0),
                    dice.roll(-2.0, 2.0),
                );
                let name = format!("NIVEL {depth}");
                block_as(&mut doc, &name, members, |record| record.base_point = base);
                let mut side = |from: f64, to: f64| {
                    let size = dice.roll(from, to);
                    if dice.roll(0.0, 1.0) < 0.4 {
                        -size
                    } else {
                        size
                    }
                };
                let scale = (side(0.3, 2.5), side(0.3, 2.5), side(0.3, 2.5));
                let layer = if depth == 2 { "MURO" } else { "0" };
                let mut i = insert(
                    &name,
                    layer,
                    (dice.roll(-50.0, 50.0), dice.roll(-50.0, 50.0)),
                )
                .with_scale(scale.0, scale.1, scale.2)
                .with_rotation(dice.roll(0.0, TAU));
                i.insert_point.z = dice.roll(-3.0, 3.0);
                i.normal = match round % 3 {
                    0 => Vector3::UNIT_Z,
                    1 => Vector3::new(0.0, 0.0, -1.0),
                    _ => Vector3::new(
                        dice.roll(-1.0, 1.0),
                        dice.roll(-1.0, 1.0),
                        dice.roll(0.2, 1.0),
                    ),
                };
                members = vec![EntityType::Insert(i.clone())];
                placed.push((i, base));
            }
            add(&mut doc, members.remove(0));
            let r = read_in(&doc, &["MURO"]);
            assert_eq!((r.unread, r.missing.len()), (0, 0));
            let world = |p: [f64; 3]| {
                let p = placed.iter().fold(p, |p, (i, base)| by_hand(i, *base, p));
                (p[0], p[1])
            };
            // Los puntos de cada curva en su bloque, por sus fórmulas.
            let arc_of = |a: Point, b: Point, bulge: f64, t: f64| {
                let half = 2.0 * bulge.atan();
                let chord = (b.0 - a.0).hypot(b.1 - a.1);
                let u = ((b.0 - a.0) / chord, (b.1 - a.1) / chord);
                // Desde `a`, la cuerda que abarca la fracción `t` del giro.
                let to = chord * (t * half).sin() / half.sin();
                let turn = -half + t * half;
                let (sin, cos) = turn.sin_cos();
                (
                    a.0 + to * (u.0 * cos - u.1 * sin),
                    a.1 + to * (u.1 * cos + u.0 * sin),
                )
            };
            let mut truth: Vec<Point> = Vec::new();
            for k in 0..=200 {
                let t = f64::from(k) / 200.0;
                truth.push(world([7.0 * t, 3.0 * t, 0.0]));
                // Reflejado por su normal, un arco se ve del otro lado del eje Y.
                let (sin, cos) = (0.3 + 3.8 * t).sin_cos();
                truth.push(world([-(2.0 + 4.0 * cos), 1.0 + 4.0 * sin, -1.5]));
                let (sin, cos) = (TAU * t).sin_cos();
                truth.push(world([1.0 + 5.0 * cos, -2.0 + 5.0 * sin, 0.0]));
                let (sin, cos) = (1.0 + 4.0 * t).sin_cos();
                truth.push(world([
                    1.0 + 3.0 * cos - 1.6 * sin,
                    1.0 + 4.0 * cos + 1.2 * sin,
                    0.0,
                ]));
                for w in bulged.windows(2) {
                    let p = arc_of((w[0].0, w[0].1), (w[1].0, w[1].1), w[0].2, t);
                    truth.push(world([p.0, p.1, 0.0]));
                }
                let s = 1.0 - t;
                let weights = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
                let p = curve.iter().zip(weights);
                let p = p.fold((0.0, 0.0), |q, (c, w)| (q.0 + c.0 * w, q.1 + c.1 * w));
                truth.push(world([p.0, p.1, 0.0]));
            }
            for &p in &truth {
                let far = away(&r.lines, p);
                assert!(far <= 1e-7, "{round}: {p:?} queda a {far}");
            }
            // Y al revés: no se lee nada que no esté en ellas.
            for &p in r.lines.iter().flat_map(|o| &o.points) {
                let far = truth
                    .iter()
                    .map(|q| (q.0 - p.0).hypot(q.1 - p.1))
                    .fold(f64::MAX, f64::min);
                assert!(far < 3.0, "{round}: {p:?} queda a {far}");
            }
        }
    }

    /// La base de un bloque es la de su entidad BLOCK, si la tiene.
    #[test]
    fn the_base_of_a_block_is_that_of_its_entity() {
        let mut doc = walls(vec![]);
        let h = add(
            &mut doc,
            EntityType::Block(Block::new("CASA", v3(3.0, 4.0))),
        );
        block_as(
            &mut doc,
            "CASA",
            vec![on("0", line((3.0, 4.0), (5.0, 4.0)))],
            |record| {
                record.block_entity_handle = h;
                record.base_point = v3(99.0, 99.0);
            },
        );
        add(
            &mut doc,
            EntityType::Insert(insert("CASA", "MURO", (10.0, 20.0))),
        );
        close_all(extent(&seen(&doc)), [10.0, 20.0, 12.0, 20.0], 1e-12);
    }

    /// Un plano inclinado se ve desde arriba: un círculo es una elipse, y lo que está
    /// en un plano vertical, una línea.
    #[test]
    fn a_tilted_plane_is_seen_from_above() {
        let tilted = Vector3::new(0.0, (PI / 3.0).sin(), (PI / 3.0).cos());
        let mut round = Circle::from_center_radius(v3(0.0, 0.0), 10.0);
        round.normal = tilted;
        let lines = seen(&walls(vec![EntityType::Circle(round.clone())]));
        close_all(extent(&lines), [-10.0, -5.0, 10.0, 5.0], CHORD);
        // También un poste: visto de lado no es redondo.
        round.radius = 0.2;
        let lines = seen(&walls(vec![EntityType::Circle(round)]));
        assert!(lines[0].points.len() > 1);
        close_all(extent(&lines), [-0.2, -0.1, 0.2, 0.1], CHORD);
        let mut upright = polyline(
            &[(0.0, 0.0, 0.0), (10.0, 0.0, 0.0), (10.0, 3.0, 0.0)],
            false,
        );
        upright.normal = Vector3::new(0.0, -1.0, 0.0);
        upright.elevation = -4.0;
        let lines = seen(&walls(vec![EntityType::LwPolyline(upright)]));
        close_all(extent(&lines), [0.0, 4.0, 10.0, 4.0], 1e-9);
        close(long(&lines), 10.0, 1e-9);
        let mut doc = walls(vec![]);
        let square = [
            (0.0, 0.0, 0.0),
            (8.0, 0.0, 0.0),
            (8.0, 8.0, 0.0),
            (0.0, 8.0, 0.0),
        ];
        block(
            &mut doc,
            "TAPA",
            vec![on("0", EntityType::LwPolyline(polyline(&square, true)))],
        );
        let i = insert("TAPA", "MURO", (0.0, 0.0)).with_normal(tilted);
        add(&mut doc, EntityType::Insert(i));
        let [x0, y0, x1, y1] = extent(&seen(&doc));
        close_all([x1 - x0, y1 - y0], [8.0, 4.0], 1e-9);
    }

    /// Lo que tiene espesor es una pared: si no está a plomo, en planta se ven sus dos
    /// bordes y lo que los une. A plomo, un borde tapa al otro.
    #[test]
    fn what_has_thickness_and_leans_is_read_whole() {
        let south = Vector3::new(0.0, -1.0, 0.0);
        let mut fence = Line::from_points(v3(0.0, 2.0), v3(8.0, 2.0));
        (fence.normal, fence.thickness) = (south, 5.0);
        let doc = walls(vec![EntityType::Line(fence.clone())]);
        let lines = seen(&doc);
        close_all(extent(&lines), [0.0, -3.0, 8.0, 2.0], 1e-9);
        close(long(&lines), 26.0, 1e-9);
        for p in [(4.0, -3.0), (0.0, 0.0), (8.0, 0.0)] {
            assert!(away(&lines, p) <= 1e-9, "{p:?}");
        }
        // También si a la zona solo llega el otro borde.
        let zone = [1.0, -4.0, 7.0, -2.0];
        let near = read(&doc.doc, &["MURO".to_string()], 1.0, zone).lines;
        assert!(away(&near, (4.0, -3.0)) <= 1e-9);

        // Un frontón de pie, extruido 5 m; su borde de abajo pasa por y = −1.
        let mut gable = polyline(&[(0.0, 0.0, 0.0), (4.0, 3.0, 0.0), (8.0, 0.0, 0.0)], false);
        (gable.normal, gable.elevation, gable.thickness) = (south, 1.0, 5.0);
        let mut heavy = Polyline2D::new();
        for v in &gable.vertices {
            heavy.add_vertex(Vertex2D::new(v3(v.location.x, v.location.y)));
        }
        (heavy.normal, heavy.elevation, heavy.thickness) = (south, 1.0, 5.0);
        for entity in [EntityType::LwPolyline(gable), EntityType::Polyline2D(heavy)] {
            let lines = seen(&walls(vec![entity]));
            close_all(extent(&lines), [0.0, -6.0, 8.0, -1.0], 1e-9);
            assert!(away(&lines, (4.0, -3.0)) <= 1e-9 && away(&lines, (0.0, -3.0)) <= 1e-9);
        }

        // Un tubo, una losa y medio tubo, inclinados: avanzan 0,6 m por cada metro.
        let leaning = Vector3::new(0.6, 0.0, 0.8);
        let mut tube = Circle::from_center_radius(v3(0.0, 0.0), 1.5);
        (tube.normal, tube.thickness) = (leaning, 4.0);
        let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(|p| v3(p.0, p.1));
        let [a, b, c, d] = corners;
        let slab = Solid::new(a, b, c, d)
            .with_normal(leaning)
            .with_thickness(4.0);
        let mut half = arc((0.0, 0.0), 1.5, 0.0, PI);
        (half.normal, half.thickness) = (leaning, 4.0);
        for (entity, reach) in [
            (EntityType::Circle(tube), [-1.2, -1.5, 3.6, 1.5]),
            (EntityType::Solid(slab), [-0.8, -1.0, 3.2, 1.0]),
            (EntityType::Arc(half), [-1.2, -1.5, 2.4, 1.5]),
        ] {
            let doc = walls(vec![entity]);
            close_all(extent(&seen(&doc)), reach, CHORD);
            let zone = [reach[2] - 0.2, reach[1], reach[2] + 1.0, reach[3]];
            let near = read(&doc.doc, &["MURO".to_string()], 1.0, zone).lines;
            assert!(!near.is_empty(), "{reach:?}");
        }

        // Un poste a plomo es un punto; en un bloque inclinado, ya no.
        let mut post = Circle::from_center_radius(v3(0.0, 0.0), 0.1);
        post.thickness = 3.0;
        let mut doc = walls(vec![EntityType::Circle(post.clone())]);
        assert_eq!(seen(&doc)[0].points, [(0.0, 0.0)]);
        block(
            &mut doc,
            "POSTE",
            vec![on("CAIDO", EntityType::Circle(post))],
        );
        let i = insert("POSTE", "0", (0.0, 0.0)).with_normal(leaning);
        add(&mut doc, EntityType::Insert(i));
        let fallen = read_in(&doc, &["CAIDO"]).lines;
        close_all(extent(&fallen), [-0.08, -0.1, 1.88, 0.1], CHORD);
        // Y una línea a plomo no cambia por su espesor.
        fence.normal = Vector3::new(0.0, 0.0, 1.0);
        let lines = seen(&walls(vec![EntityType::Line(fence)]));
        assert_eq!((lines.len(), lines[0].points.len()), (1, 2));
    }

    /// Una inserción en matriz son todas sus copias, con la separación girada con el
    /// bloque y sin su escala.
    #[test]
    fn an_array_is_all_its_copies() {
        let mut doc = walls(vec![]);
        block(
            &mut doc,
            "TRAMO",
            vec![on("0", line((0.0, 0.0), (1.0, 0.0)))],
        );
        let of = |change: &dyn Fn(&mut Insert)| {
            let mut doc = FakeDoc {
                doc: doc.doc.clone(),
                ..FakeDoc::default()
            };
            let mut i = insert("TRAMO", "MURO", (100.0, 200.0));
            change(&mut i);
            add(&mut doc, EntityType::Insert(i));
            read_in(&doc, &["MURO"])
        };
        let r = of(&|i| {
            i.rotation = FRAC_PI_2;
            i.set_x_scale(2.0);
            (i.column_count, i.row_count) = (3, 2);
            (i.column_spacing, i.row_spacing) = (10.0, 20.0);
        });
        assert_eq!((r.lines.len(), r.unread), (6, 0));
        for column in 0..3 {
            for row in 0..2 {
                let (x, y) = (
                    100.0 - 20.0 * f64::from(row),
                    200.0 + 10.0 * f64::from(column),
                );
                assert!(away(&r.lines, (x, y)) <= 1e-9 && away(&r.lines, (x, y + 2.0)) <= 1e-9);
            }
        }
        // Reflejada por su normal, las columnas van para el otro lado.
        let flipped = of(&|i| {
            i.normal = Vector3::new(0.0, 0.0, -1.0);
            (i.column_count, i.column_spacing) = (2, 10.0);
        });
        close_all(extent(&flipped.lines), [-111.0, 200.0, -100.0, 200.0], 1e-9);
        // Un archivo puede decir cero filas y columnas: es una sola copia.
        for is_array in [false, true] {
            let one = of(&|i| {
                (i.column_count, i.row_count) = (0, 0);
                if is_array {
                    i.mark_as_minsert();
                }
            });
            assert_eq!((one.lines.len(), one.unread), (1, 0));
        }
        // De más de 20 000 copias OCS dibuja una: las demás se dicen, no se callan.
        let huge = of(&|i| {
            (i.column_count, i.row_count) = (200, 200);
            (i.column_spacing, i.row_spacing) = (10.0, 10.0);
        });
        assert_eq!((huge.lines.len(), huge.unread), (1, 1));
        // Dentro de un bloque, OCS le aplica la escala también a la separación, y
        // dibuja las copias donde no dice el archivo: se leen en su lugar, y se avisa.
        for (scale, unread) in [((1.0, 1.0), 0), ((0.5, 0.5), 1), ((1.0, -1.0), 1)] {
            let mut doc = FakeDoc {
                doc: doc.doc.clone(),
                ..FakeDoc::default()
            };
            let mut i = insert("TRAMO", "MURO", (0.0, 0.0)).with_scale(scale.0, scale.1, 1.0);
            (i.column_count, i.column_spacing) = (3, 10.0);
            block(&mut doc, "PLANO", vec![EntityType::Insert(i)]);
            add(
                &mut doc,
                EntityType::Insert(insert("PLANO", "0", (5.0, 0.0))),
            );
            let r = read_in(&doc, &["MURO"]);
            let starts: Vec<Point> = r.lines.iter().map(|o| o.points[0]).collect();
            assert_eq!(starts, [(5.0, 0.0), (15.0, 0.0), (25.0, 0.0)]);
            assert_eq!(r.unread, unread, "{scale:?}");
        }
        // Un recorte dentro de un bloque inclinado, OCS lo aplana: también se avisa.
        for (normal, unread) in [((0.0, 0.0, 1.0), 0), ((0.6, 0.0, 0.8), 1)] {
            let mut doc = FakeDoc {
                doc: doc.doc.clone(),
                ..FakeDoc::default()
            };
            let inner = EntityType::Insert(insert("TRAMO", "MURO", (0.0, 0.0)));
            block(&mut doc, "PLANO", vec![inner]);
            let inner = doc.doc.block_records.get("PLANO").unwrap().entity_handles[0];
            let whole = Matrix4::identity();
            clip(&mut doc, inner, &[(-1.0, -1.0), (0.5, 1.0)], whole, whole);
            let normal = Vector3::new(normal.0, normal.1, normal.2);
            let i = insert("PLANO", "0", (0.0, 0.0)).with_normal(normal);
            add(&mut doc, EntityType::Insert(i));
            let r = read_in(&doc, &["MURO"]);
            close(long(&r.lines), 0.5, 1e-9);
            assert_eq!(r.unread, unread, "{normal:?}");
        }
    }

    /// Un bloque que se contiene a sí mismo no se recorre sin fin.
    #[test]
    fn a_block_inside_itself_ends() {
        let mut doc = walls(vec![]);
        block(
            &mut doc,
            "ESPEJO",
            vec![
                on("0", line((0.0, 0.0), (1.0, 0.0))),
                EntityType::Insert(insert("ESPEJO", "0", (0.0, 5.0))),
            ],
        );
        add(
            &mut doc,
            EntityType::Insert(insert("ESPEJO", "MURO", (0.0, 0.0))),
        );
        assert_eq!(rows(&doc, "MURO"), [0]);
        assert_eq!(layers(&doc.doc), ["MURO"]);
        // Dos que se contienen uno al otro: el segundo muestra lo del primero.
        let mut doc = walls(vec![]);
        for (name, other, y) in [("IDA", "VUELTA", 1.0), ("VUELTA", "IDA", 10.0)] {
            let inner = EntityType::Insert(insert(other, "0", (0.0, y)));
            let own = on("MURO", line((0.0, 0.0), (1.0, 0.0)));
            let members = if name == "IDA" {
                vec![inner, own]
            } else {
                vec![inner]
            };
            block(&mut doc, name, members);
        }
        add(&mut doc, EntityType::Insert(insert("IDA", "0", (0.0, 0.0))));
        add(
            &mut doc,
            EntityType::Insert(insert("VUELTA", "0", (0.0, 100.0))),
        );
        assert_eq!(rows(&doc, "MURO"), [0, 110]);
    }

    /// Un diccionario de `owner` con sus entradas; devuelve su identificador.
    fn dictionary(doc: &mut FakeDoc, owner: Handle, entries: &[(&str, Handle)]) -> Handle {
        let mut d = Dictionary::new();
        (d.handle, d.owner) = (doc.doc.allocate_handle(), owner);
        entries.iter().for_each(|(key, h)| d.add_entry(*key, *h));
        let h = d.handle;
        doc.doc.objects.insert(h, ObjectType::Dictionary(d));
        h
    }

    /// La escala de anotación de 1 a `drawing`, entre las del dibujo.
    fn scale(doc: &mut FakeDoc, drawing: f64) -> Handle {
        let mut s = Scale::new(&format!("1:{drawing}"), 1.0, drawing);
        s.handle = doc.doc.allocate_handle();
        let h = s.handle;
        doc.doc.objects.insert(h, ObjectType::Scale(s));
        h
    }

    /// La marca de que algo es anotativo, o de que dejó de serlo.
    fn annotative(on: i16) -> codec::xdata::ExtendedDataRecord {
        let mut mark = codec::xdata::ExtendedDataRecord::new("AcadAnnotative");
        for value in [1, on] {
            mark.add_value(codec::xdata::XDataValue::Integer16(value));
        }
        mark
    }

    /// Guarda cómo se ve `entity` en cada escala: cuál, si es la suya y qué cambia.
    fn represent(doc: &mut FakeDoc, entity: Handle, views: Vec<(Handle, bool, ObjectContextKind)>) {
        let mut leaves = Vec::new();
        for (scale, is_default, kind) in views {
            let leaf = ObjectContextData {
                handle: doc.doc.allocate_handle(),
                owner_handle: Handle::NULL,
                reactors: Vec::new(),
                xdictionary_handle: None,
                class_version: 4,
                has_file_to_extension_dictionary: true,
                uses_legacy_mleader_context_base: false,
                is_default,
                scale,
                kind,
            };
            leaves.push((format!("*A{}", leaves.len() + 1), leaf.handle));
            let handle = leaf.handle;
            let leaf = ObjectType::ObjectContextData(Box::new(leaf));
            doc.doc.objects.insert(handle, leaf);
        }
        let leaves: Vec<_> = leaves.iter().map(|(key, h)| (key.as_str(), *h)).collect();
        let scales = dictionary(doc, Handle::NULL, &leaves);
        let manager = dictionary(doc, Handle::NULL, &[("ACDB_ANNOTATIONSCALES", scales)]);
        let root = dictionary(doc, entity, &[("AcDbContextDataManager", manager)]);
        let common = doc.doc.get_entity_mut(entity).unwrap().common_mut();
        common.xdictionary_handle = Some(root);
    }

    /// Un bloque anotativo se lee como se ve en la escala de anotación del dibujo.
    #[test]
    fn an_annotative_block_is_read_at_the_scale_in_sight() {
        let mut doc = walls(vec![]);
        let [at_100, at_200] = [100.0, 200.0].map(|k| scale(&mut doc, k));
        block(&mut doc, "POSTE", vec![on("0", circle((0.0, 0.0), 0.001))]);
        // Uno crece con la escala; el otro guarda cómo se ve en cada una.
        let mut grows = insert("POSTE", "MURO", (5.0, 5.0));
        let mark = codec::xdata::ExtendedDataRecord::new("AcAnnotativeData");
        grows.common.extended_data.add_record(mark);
        add(&mut doc, EntityType::Insert(grows));
        let kept = insert("POSTE", "MURO", (10.0, 0.0)).with_uniform_scale(100.0);
        let kept = add(&mut doc, EntityType::Insert(kept));
        let view = |x: f64, size: f64| ObjectContextKind::BlkRef {
            rotation: 0.0,
            insertion: v3(x, 0.0),
            scale_factor: Vector3::new(size, size, size),
        };
        let views = vec![
            (at_200, false, view(12.0, 250.0)),
            (at_100, true, view(77.0, 7.0)),
        ];
        represent(&mut doc, kept, views);
        let posts = |doc: &FakeDoc| -> Vec<(f64, f64)> {
            let lines = seen(doc);
            assert_eq!(lines.len(), 2);
            lines.iter().map(|o| (o.points[0].0, o.radius)).collect()
        };
        doc.doc.header.current_annotation_scale = "1:200".into();
        for ((x, radius), (at, size)) in posts(&doc).into_iter().zip([(5.0, 0.2), (12.0, 0.25)]) {
            close_all([x, radius], [at, size], 1e-9);
        }
        // En la escala propia de la inserción vale lo que ella dice.
        doc.doc.header.current_annotation_scale = "1:100".into();
        for ((x, radius), (at, size)) in posts(&doc).into_iter().zip([(5.0, 0.1), (10.0, 0.1)]) {
            close_all([x, radius], [at, size], 1e-9);
        }
        // Sin la escala entre las del dibujo, vale la de su cabecera; sin una
        // representación para ella, la propia.
        doc.doc.header.current_annotation_scale = "1:50".into();
        doc.doc.header.annotation_scale_value = 0.02;
        close(posts(&doc)[0].1, 0.05, 1e-9);
        close_all([posts(&doc)[1].0, posts(&doc)[1].1], [10.0, 0.1], 1e-9);
        // Las escalas que guarda ya no valen si ella, o su bloque, dejó de ser anotativa.
        doc.doc.header.current_annotation_scale = "1:200".into();
        let mut begin = Block::new("POSTE", v3(0.0, 0.0));
        begin.common.extended_data.add_record(annotative(0));
        let begin = add(&mut doc, EntityType::Block(begin));
        let record = doc.doc.block_records.get_mut("POSTE").unwrap();
        record.block_entity_handle = begin;
        let record = record.handle;
        close(posts(&doc)[1].1, 0.1, 1e-9);
        // Primero vale lo que dice ella; después, su bloque.
        for (on, radius) in [(1, 0.25), (0, 0.1)] {
            doc.doc.set_object_xdata_record(record, annotative(on));
            close(posts(&doc)[1].1, radius, 1e-9);
        }
        let common = doc.doc.get_entity_mut(kept).unwrap().common_mut();
        common.extended_data.add_record(annotative(1));
        close(posts(&doc)[1].1, 0.25, 1e-9);
    }

    /// Con ANNOALLVISIBLE en 0 solo se ve lo anotativo que tiene la escala del dibujo.
    #[test]
    fn what_is_annotative_for_another_scale_is_not_seen() {
        let mut doc = walls(vec![]);
        let [at_50, at_100] = [50.0, 100.0].map(|k| scale(&mut doc, k));
        doc.doc.header.current_annotation_scale = "1:50".into();
        for (name, flag) in [
            ("CORRIENTE", None),
            ("ANOTATIVO", Some(1)),
            ("DEJO", Some(0)),
        ] {
            block(&mut doc, name, vec![on("0", line((0.0, 0.0), (1.0, 0.0)))]);
            if let Some(flag) = flag {
                let record = doc.doc.block_records.get(name).unwrap().handle;
                doc.doc.set_object_xdata_record(record, annotative(flag));
            }
        }
        // Cada inserción, en su fila: su bloque, lo que dice ella y sus escalas.
        let own = |i: &Insert| ObjectContextKind::BlkRef {
            rotation: i.rotation,
            insertion: i.insert_point,
            scale_factor: Vector3::new(1.0, 1.0, 1.0),
        };
        let place =
            |doc: &mut FakeDoc, name: &str, y: f64, flag: Option<i16>, scales: &[Handle]| {
                let mut i = insert(name, "MURO", (0.0, y));
                if let Some(flag) = flag {
                    i.common.extended_data.add_record(annotative(flag));
                }
                let kind = own(&i);
                let h = add(doc, EntityType::Insert(i));
                if !scales.is_empty() {
                    let views = scales.iter().enumerate();
                    let views = views.map(|(k, s)| (*s, k == 0, kind.clone())).collect();
                    represent(doc, h, views);
                }
            };
        place(&mut doc, "ANOTATIVO", 1.0, None, &[at_50]);
        place(&mut doc, "ANOTATIVO", 2.0, None, &[at_100]);
        place(&mut doc, "ANOTATIVO", 3.0, None, &[at_100, at_50]);
        place(&mut doc, "CORRIENTE", 4.0, None, &[at_100]);
        // La que dejó de ser anotativa se ve siempre.
        place(&mut doc, "ANOTATIVO", 5.0, Some(0), &[at_100]);
        place(&mut doc, "DEJO", 6.0, None, &[at_100]);
        // Sin ninguna escala no hay cuál mostrar.
        place(&mut doc, "ANOTATIVO", 7.0, None, &[]);
        place(&mut doc, "ANOTATIVO", 8.0, Some(0), &[]);
        place(&mut doc, "CORRIENTE", 9.0, Some(1), &[]);
        // Dentro de otro bloque es igual, salvo la que no tiene ninguna.
        let inner = [11.0, 12.0, 13.0].map(|y| insert("ANOTATIVO", "MURO", (0.0, y)));
        let members = inner.iter().cloned().map(EntityType::Insert).collect();
        block(&mut doc, "FUERA", members);
        let members = doc.doc.block_records.get("FUERA").unwrap();
        let members = members.entity_handles.clone();
        for ((h, i), at) in members.into_iter().zip(&inner).zip([at_100, at_50]) {
            represent(&mut doc, h, vec![(at, true, own(i))]);
        }
        add(
            &mut doc,
            EntityType::Insert(insert("FUERA", "MURO", (0.0, 0.0))),
        );
        let everything = [1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13];
        assert_eq!(rows(&doc, "MURO"), everything);
        for (value, expected) in [("1", &everything[..]), ("0", &[1, 3, 5, 6, 8, 9, 12, 13])] {
            assert!(doc.doc.set_drawing_variable("ANNOALLVISIBLE", value));
            assert_eq!(rows(&doc, "MURO"), expected, "ANNOALLVISIBLE {value}");
        }
        doc.doc.header.current_annotation_scale = "1:100".into();
        assert_eq!(rows(&doc, "MURO"), [2, 3, 4, 5, 6, 8, 9, 11, 13]);
        // Un sombreado anotativo, lo mismo.
        let mut hatch = Hatch::new();
        let mut path = BoundaryPath::external();
        path.edges.push(square(1.0));
        hatch.paths.push(path);
        let h = add(&mut doc, on("VEREDA", EntityType::Hatch(Box::new(hatch))));
        assert_eq!(read_in(&doc, &["VEREDA"]).lines.len(), 1);
        let kind = ObjectContextKind::HatchScale(HatchScaleContext {
            pattern_lines: Vec::new(),
            pattern_scale: 1.0,
            pattern_base: v3(0.0, 0.0),
            loops: Vec::new(),
        });
        represent(&mut doc, h, vec![(at_50, true, kind)]);
        assert_eq!(read_in(&doc, &["VEREDA"]).missing, ["VEREDA"]);
        assert_eq!(layers(&doc.doc), ["MURO"]);
    }

    // --- Las referencias externas ---

    /// Un dibujo con la referencia PLANO, girada 30° y al doble, que trae otra
    /// girada 90°.
    fn with_references() -> (FakeDoc, Handle) {
        let mut doc = walls(vec![]);
        block_as(
            &mut doc,
            "PLANO|POSTES",
            vec![
                on("PLANO|POSTES|POSTE", circle((3.0, 0.0), 0.1)),
                on("0", line((0.0, 0.0), (1.0, 0.0))),
            ],
            // Así deja OCS una referencia dentro de otra.
            |record| {
                record.flags.is_external = true;
                record.xref_path = "postes.dwg".into();
            },
        );
        let nested = insert("PLANO|POSTES", "PLANO|MURO", (10.0, 0.0)).with_rotation(FRAC_PI_2);
        reference(
            &mut doc,
            "PLANO",
            vec![
                on("PLANO|SOLERA", line((0.0, 0.0), (10.0, 0.0))),
                EntityType::Insert(nested),
            ],
        );
        for name in ["PLANO|SOLERA", "PLANO|MURO", "PLANO|POSTES|POSTE"] {
            state(&mut doc, name, false, false);
        }
        let i = insert("PLANO", "0", (1000.0, 2000.0))
            .with_rotation(PI / 6.0)
            .with_uniform_scale(2.0);
        let h = add(&mut doc, EntityType::Insert(i));
        (doc, h)
    }

    /// Dónde queda el punto (x, y) de la referencia PLANO de `with_references`.
    fn in_the_plan(x: f64, y: f64) -> Point {
        let (sin, cos) = (PI / 6.0).sin_cos();
        (
            1000.0 + 2.0 * (x * cos - y * sin),
            2000.0 + 2.0 * (x * sin + y * cos),
        )
    }

    #[test]
    fn a_reference_is_read_where_it_is_placed() {
        let (doc, _) = with_references();
        let kerb = read_in(&doc, &["PLANO|SOLERA"]);
        assert_eq!(
            (kerb.lines.len(), kerb.unread, kerb.missing.len()),
            (1, 0, 0)
        );
        let ends = [in_the_plan(0.0, 0.0), in_the_plan(10.0, 0.0)];
        for (p, q) in kerb.lines[0].points.iter().zip(ends) {
            close_all([p.0, p.1], [q.0, q.1], 1e-9);
        }
        let post = read_in(&doc, &["PLANO|POSTES|POSTE"]).lines;
        assert_eq!((post.len(), post[0].points.len()), (1, 1));
        let at = in_the_plan(10.0, 3.0);
        close_all(
            [post[0].points[0].0, post[0].points[0].1],
            [at.0, at.1],
            1e-9,
        );
        close(post[0].radius, 0.2, 1e-12);
        // Lo que está en la 0 de la de adentro se ve en la capa de su inserción.
        let wall = read_in(&doc, &["plano|muro"]).lines;
        assert!(away(&wall, in_the_plan(10.0, 1.0)) <= 1e-9);
        assert_eq!(
            layers(&doc.doc),
            ["PLANO|MURO", "PLANO|POSTES|POSTE", "PLANO|SOLERA"]
        );
    }

    /// Una referencia sin cargar se dice por su nombre, también dentro de otra, si podría
    /// traer algo de las capas elegidas: las suyas empiezan por su nombre, y lo que tenga en
    /// la 0 se ve en la de su inserción.
    #[test]
    fn a_reference_that_is_not_loaded_is_said() {
        let mut doc = walls(vec![line((0.0, 0.0), (1.0, 0.0))]);
        reference(&mut doc, "TOPOGRAFÍA", vec![]);
        block_as(&mut doc, "PLANO|SERVICIOS", vec![], |record| {
            record.flags.is_external = true;
            record.xref_path = "servicios.dwg".into();
        });
        let nested = EntityType::Insert(insert("PLANO|SERVICIOS", "0", (0.0, 0.0)));
        reference(&mut doc, "PLANO", vec![nested]);
        for name in ["SIN INSERTAR", "CONGELADA", "APAGADA"] {
            reference(&mut doc, name, vec![]);
        }
        state(&mut doc, "MARCOS", false, true);
        state(&mut doc, "OCULTA", true, false);
        for (name, layer) in [
            ("TOPOGRAFÍA", "BASE"),
            ("PLANO", "PLANOS"),
            ("PLANO", "PLANOS"),
            ("CONGELADA", "MARCOS"),
            ("APAGADA", "OCULTA"),
        ] {
            add(
                &mut doc,
                EntityType::Insert(insert(name, layer, (0.0, 0.0))),
            );
        }
        let r = read_in(&doc, &["MURO"]);
        assert_eq!((r.lines.len(), r.unread), (1, 0));
        let none: &[&str] = &[];
        for (chosen, missing, unloaded) in [
            // Ninguna puede traer algo de MURO.
            (&["MURO"][..], none, none),
            // Las capas de una sin cargar no se repiten.
            (&["topografía|solera", "MURO"], none, &["TOPOGRAFÍA"][..]),
            (&["PLANO|SERVICIOS|MURO"], none, &["PLANO|SERVICIOS"]),
            // En la capa de su inserción podría haber algo de su 0.
            (&["BASE"], &["BASE"][..], &["TOPOGRAFÍA"]),
            (&["PLANOS"], &["PLANOS"], &["PLANO|SERVICIOS"]),
            // Otra de nombre parecido, una sin insertar y una que no se ve.
            (&["TOPO|MURO"], &["TOPO|MURO"], none),
            (&["SIN INSERTAR|MURO"], &["SIN INSERTAR|MURO"], none),
            (&["CONGELADA|MURO"], &["CONGELADA|MURO"], none),
            (&["MARCOS"], &["MARCOS"], none),
            // Una inserción apagada muestra lo de sus otras capas, y no lo de su 0.
            (&["APAGADA|MURO"], none, &["APAGADA"]),
            (&["OCULTA"], &["OCULTA"], none),
        ] {
            let r = read_in(&doc, chosen);
            assert_eq!(r.missing, missing, "{chosen:?}");
            assert_eq!(r.unloaded, unloaded, "{chosen:?}");
        }
        // Un bloque vacío que no es una referencia no falta.
        let mut doc = walls(vec![line((0.0, 0.0), (1.0, 0.0))]);
        block(&mut doc, "VACÍO", vec![]);
        add(
            &mut doc,
            EntityType::Insert(insert("VACÍO", "0", (0.0, 0.0))),
        );
        assert!(read_in(&doc, &["MURO"]).unloaded.is_empty());
        // Uno que el dibujo no define, sí: no se sabe qué traía.
        add(
            &mut doc,
            EntityType::Insert(insert("PERDIDO", "0", (0.0, 0.0))),
        );
        assert_eq!(read_in(&doc, &["MURO"]).unloaded, ["PERDIDO"]);
    }

    /// Una capa elegida que ya no tiene nada a la vista se dice: porque se borró, se
    /// renombró, se vació, se apagó o se congeló.
    #[test]
    fn a_chosen_layer_with_nothing_in_sight_is_said() {
        let mut doc = walls(vec![line((0.0, 0.0), (1.0, 0.0))]);
        for name in ["VACIA", "APAGADA", "CONGELADA", "LEJOS"] {
            state(&mut doc, name, name == "APAGADA", name == "CONGELADA");
        }
        add(&mut doc, on("APAGADA", line((0.0, 1.0), (1.0, 1.0))));
        add(&mut doc, on("CONGELADA", line((0.0, 1.0), (1.0, 1.0))));
        add(&mut doc, on("LEJOS", line((1e6, 1.0), (1e6, 2.0))));
        add(
            &mut doc,
            on("ROTA", EntityType::Unknown(UnknownEntity::new("COSA"))),
        );
        let layers = [
            "muro",
            "VACIA",
            "BORRADA",
            "APAGADA",
            "CONGELADA",
            "LEJOS",
            "ROTA",
        ];
        let layers: Vec<String> = layers.iter().map(|l| l.to_string()).collect();
        let r = read(&doc.doc, &layers, 1.0, [-10.0, -10.0, 10.0, 10.0]);
        assert_eq!((r.lines.len(), r.unread), (1, 1));
        assert_eq!(r.missing, ["VACIA", "BORRADA", "APAGADA", "CONGELADA"]);
    }

    // --- Los recortes (XCLIP) ---

    /// Recorta la inserción `insert` por `points`, con las dos matrices que guarda el
    /// dibujo; devuelve el recorte.
    fn clip(
        doc: &mut FakeDoc,
        insert: Handle,
        points: &[Point],
        inverse: Matrix4,
        bound: Matrix4,
    ) -> Handle {
        let spatial = doc.doc.allocate_handle();
        let filters = dictionary(doc, insert, &[("SPATIAL", spatial)]);
        let root = dictionary(doc, insert, &[("ACAD_FILTER", filters)]);
        let mut filter = SpatialFilter::new();
        (filter.handle, filter.owner) = (spatial, filters);
        filter.boundary_points = points.iter().map(|p| Vector2::new(p.0, p.1)).collect();
        filter.inverse_block_transform = inverse;
        filter.clip_bound_transform = bound;
        let filter = ObjectType::SpatialFilter(Box::new(filter));
        doc.doc.objects.insert(spatial, filter);
        if let Some(ObjectType::Dictionary(d)) = doc.doc.objects.get_mut(&filters) {
            d.owner = root;
        }
        let common = doc.doc.get_entity_mut(insert).unwrap().common_mut();
        common.xdictionary_handle = Some(root);
        spatial
    }

    /// Un bloque con `members`, girado 90° y al doble en (100, 50), y la inversa de esa
    /// inserción, hecha a mano.
    fn turned(members: Vec<EntityType>) -> (FakeDoc, Handle, Matrix4) {
        let mut doc = walls(vec![]);
        reference(&mut doc, "PLANO", members);
        let i = insert("PLANO", "MURO", (100.0, 50.0))
            .with_rotation(FRAC_PI_2)
            .with_uniform_scale(2.0);
        let h = add(&mut doc, EntityType::Insert(i));
        let inverse = Matrix4 {
            m: [
                [0.0, 0.5, 0.0, -25.0],
                [-0.5, 0.0, 0.0, 50.0],
                [0.0, 0.0, 0.5, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        };
        (doc, h, inverse)
    }

    /// De una referencia recortada cuenta lo que queda dentro del borde, y el borde se
    /// mueve con ella.
    #[test]
    fn what_a_clip_hides_does_not_count() {
        // En el dibujo, la línea va de (90, −50) a (90, 150).
        let long_line = || vec![on("0", line((-50.0, 5.0), (50.0, 5.0)))];
        let (mut doc, h, inverse) = turned(long_line());
        close_all(extent(&seen(&doc)), [90.0, -50.0, 90.0, 150.0], 1e-9);
        let corners = [(95.0, 70.0), (85.0, 60.0)];
        let filter = clip(&mut doc, h, &corners, inverse, Matrix4::identity());
        close_all(extent(&seen(&doc)), [90.0, 60.0, 90.0, 70.0], 1e-9);
        let Some(EntityType::Insert(i)) = doc.doc.get_entity_mut(h) else {
            panic!("la inserción")
        };
        i.insert_point.x += 7.0;
        close_all(extent(&seen(&doc)), [97.0, 60.0, 97.0, 70.0], 1e-9);
        let Some(ObjectType::SpatialFilter(f)) = doc.doc.objects.get_mut(&filter) else {
            panic!("el recorte")
        };
        f.display_enabled = false;
        close(long(&seen(&doc)), 200.0, 1e-9);

        // El borde, en su propio sistema: corrido (−85, −60) y girado 90°.
        let (mut doc, h, inverse) = turned(long_line());
        let bound = Matrix4 {
            m: [
                [0.0, 1.0, 0.0, -60.0],
                [-1.0, 0.0, 0.0, 85.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        };
        clip(&mut doc, h, &[(0.0, 0.0), (10.0, -10.0)], inverse, bound);
        close_all(extent(&seen(&doc)), [90.0, 60.0, 90.0, 70.0], 1e-9);

        // Un borde en U, que la línea cruza dos veces.
        let (mut doc, h, inverse) = turned(long_line());
        let u = [
            (80.0, 60.0),
            (100.0, 60.0),
            (100.0, 100.0),
            (80.0, 100.0),
            (80.0, 90.0),
            (95.0, 90.0),
            (95.0, 70.0),
            (80.0, 70.0),
        ];
        clip(&mut doc, h, &u, inverse, Matrix4::identity());
        let lines = seen(&doc);
        close(long(&lines), 20.0, 1e-9);
        assert!(away(&lines, (90.0, 65.0)) <= 1e-9 && away(&lines, (90.0, 95.0)) <= 1e-9);
        close(away(&lines, (90.0, 80.0)), 10.0, 1e-9);

        // Uno invertido esconde lo de adentro. OCS lo guarda como un marco en torno a todo,
        // unido al borde por una ranura.
        let (mut doc, h, inverse) = turned(long_line());
        let inner = [(80.0, 60.0), (100.0, 60.0), (100.0, 70.0), (80.0, 70.0)];
        let slit = [
            (-900.0, 70.0),
            (-900.0, 900.0),
            (900.0, 900.0),
            (900.0, -900.0),
        ];
        let back = [(-900.0, -900.0), (-900.0, 69.99), (80.0, 69.99)];
        let ring: Vec<Point> = inner.into_iter().chain(slit).chain(back).collect();
        clip(&mut doc, h, &ring, inverse, Matrix4::identity());
        let lines = seen(&doc);
        close(long(&lines), 190.0, 1e-9);
        close(away(&lines, (90.0, 65.0)), 5.0, 1e-9);

        // Una línea justo en el borde se ve, sea cual sea el lado.
        for x in [81.0, 99.0] {
            let (mut doc, h, inverse) = turned(long_line());
            clip(
                &mut doc,
                h,
                &[(90.0, 60.0), (x, 70.0)],
                inverse,
                Matrix4::identity(),
            );
            close_all(extent(&seen(&doc)), [90.0, 60.0, 90.0, 70.0], 1e-9);
        }
    }

    /// Un poste dentro del recorte sigue siendo un poste; uno en el borde, el pedazo
    /// que se ve; uno afuera, nada.
    #[test]
    fn a_post_is_clipped_too() {
        let post = |y: f64| on("0", circle((0.0, y), 0.1));
        let (mut doc, h, inverse) = turned(vec![post(0.0), post(5.0), post(20.0)]);
        // En el dibujo: (100, 50), (90, 50) y (60, 50), de 0,2 m de radio.
        clip(
            &mut doc,
            h,
            &[(90.0, 0.0), (110.0, 99.0)],
            inverse,
            Matrix4::identity(),
        );
        let lines = seen(&doc);
        let posts: Vec<_> = lines.iter().filter(|o| o.points.len() == 1).collect();
        assert_eq!(posts.len(), 1);
        close_all(
            [posts[0].points[0].0, posts[0].points[0].1],
            [100.0, 50.0],
            1e-9,
        );
        close_all(extent(&lines), [90.0, 49.8, 100.0, 50.2], CHORD);
        assert!(away(&lines, (90.2, 50.0)) <= 1e-9 && away(&lines, (89.8, 50.0)) > 0.19);
    }

    /// Un relleno cortado por el recorte termina donde se ve que termina: en el borde.
    #[test]
    fn a_clipped_fill_ends_at_the_border() {
        let mut h = Hatch::new();
        let ring = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let ring = ring.iter().map(|p| Vector2::new(p.0, p.1)).collect();
        let mut path = BoundaryPath::external();
        path.add_edge(BoundaryEdge::Polyline(PolylineEdge::new(ring, true)));
        h.paths.push(path);
        // En el dibujo, el cuadrado va de (80, 50) a (100, 70).
        let (mut doc, i, inverse) = turned(vec![on("0", EntityType::Hatch(Box::new(h)))]);
        clip(
            &mut doc,
            i,
            &[(90.0, 0.0), (200.0, 200.0)],
            inverse,
            Matrix4::identity(),
        );
        let lines = seen(&doc);
        close_all(extent(&lines), [90.0, 50.0, 100.0, 70.0], 1e-9);
        assert!(away(&lines, (90.0, 60.0)) <= 1e-9);
        close(long(&lines), 60.0, 1e-9);
        // También si la zona solo alcanza el corte, y no el contorno.
        let layers = ["MURO".to_string()];
        let near = read(&doc.doc, &layers, 1.0, [89.0, 55.0, 91.0, 65.0]).lines;
        assert!(away(&near, (90.0, 60.0)) <= 1e-9);
        // Una flecha es ancha en la punta y no en el astil. En el dibujo, el astil sube
        // de (100, 50) a (100, 70), y a su izquierda el borde del recorte está vacío.
        let mut arrow = polyline(
            &[(0.0, 0.0, 0.0), (10.0, 0.0, 0.0), (12.0, 0.0, 0.0)],
            false,
        );
        arrow.vertices[1].start_width = 1.0;
        let (mut doc, i, inverse) = turned(vec![on("0", EntityType::LwPolyline(arrow))]);
        clip(
            &mut doc,
            i,
            &[(80.0, 20.0), (200.0, 100.0)],
            inverse,
            Matrix4::identity(),
        );
        close_all(extent(&seen(&doc)), [99.0, 50.0, 101.0, 74.0], 1e-9);
        // De un sombreado que no se lee entero no se sabe qué hay dentro.
        let mut torn = Hatch::new();
        let mut path = BoundaryPath::external();
        for (a, b) in [((0.0, 0.0), (10.0, 0.0)), ((10.0, 0.0), (f64::NAN, 5.0))] {
            let [start, end] = [a, b].map(|p: Point| Vector2::new(p.0, p.1));
            path.add_edge(BoundaryEdge::Line(LineEdge { start, end }));
        }
        torn.paths.push(path);
        let (mut doc, i, inverse) = turned(vec![on("0", EntityType::Hatch(Box::new(torn)))]);
        clip(
            &mut doc,
            i,
            &[(80.0, 20.0), (200.0, 100.0)],
            inverse,
            Matrix4::identity(),
        );
        let r = read_in(&doc, &["MURO"]);
        assert_eq!(r.unread, 1);
        close_all(extent(&r.lines), [100.0, 50.0, 100.0, 70.0], 1e-9);
    }

    /// El borde de un recorte se lee donde corta la franja de una polilínea ancha, y
    /// en ninguna otra parte, con la forma que sea.
    #[test]
    fn a_border_is_read_only_where_it_cuts_the_fill() {
        let mut dice = Dice(20_261_225);
        let [mut inside, mut outside] = [0; 2];
        for round in 0..80 {
            // Tramos rectos y en arco, de anchos distintos, y algunos sin ancho.
            let vertices: Vec<_> = (0..3 + round % 4)
                .map(|k| {
                    let bulge = [0.0, dice.roll(-0.9, 0.9)][(round + k) % 2];
                    (dice.roll(-20.0, 20.0), dice.roll(-20.0, 20.0), bulge)
                })
                .collect();
            let mut band = polyline(&vertices, round % 3 == 0);
            for (k, v) in band.vertices.iter_mut().enumerate() {
                let width = [0.0, 1.0, 3.0][(round + k) % 3] * dice.roll(0.8, 1.2);
                (v.start_width, v.end_width) = (width, width);
            }
            // En cuántos tramos está `p`, y si está cerca del costado de alguno.
            let n = vertices.len();
            let legs = if band.is_closed { n } else { n - 1 };
            let over = |p: Point| {
                let mut found = (0, false);
                for i in 0..legs {
                    let ((x0, y0, bulge), (x1, y1, _)) = (vertices[i], vertices[(i + 1) % n]);
                    let half = band.vertices[i].start_width / 2.0;
                    let chord = (x1 - x0).hypot(y1 - y0);
                    let (u, v) = ((x1 - x0) / chord, (y1 - y0) / chord);
                    // A lo largo de la cuerda y a su izquierda, desde su mitad.
                    let (x, y) = (p.0 - (x0 + x1) / 2.0, p.1 - (y0 + y1) / 2.0);
                    let (along, left) = (x * u + y * v, y * u - x * v);
                    // Cuánto le falta para salirse del tramo, por sus puntas y por sus
                    // costados.
                    let margin = if bulge == 0.0 {
                        (chord / 2.0 - along.abs()).min(half - left.abs())
                    } else {
                        let turn = 2.0 * f64::atan(bulge);
                        let radius = chord / (2.0 * turn.sin().abs());
                        let height = left - chord / (2.0 * turn.tan());
                        // Desde el centro, el arco abarca `turn` a cada lado del medio.
                        let from_middle = (along).atan2(-height * bulge.signum()).abs();
                        let r = along.hypot(height);
                        ((turn.abs() - from_middle) * r).min(half - (r - radius).abs())
                    };
                    found.0 += usize::from(margin > 0.0);
                    found.1 |= margin.abs() < 1e-3;
                    // El bisel que lo une al que sigue, si alguno de los dos es un
                    // arco: un triángulo a cada lado del vértice.
                    let after = (i + 1) % n;
                    let arc = bulge != 0.0 || vertices[after].2 != 0.0;
                    if !arc || (after == 0 && !band.is_closed) || after == legs {
                        continue;
                    }
                    let (x2, y2, _) = vertices[(after + 1) % n];
                    // Un arco sale y llega medio giro apartado de su cuerda.
                    let before = (y1 - y0).atan2(x1 - x0) + 2.0 * f64::atan(bulge);
                    let next = (y2 - y1).atan2(x2 - x1) - 2.0 * f64::atan(vertices[after].2);
                    for side in [FRAC_PI_2, -FRAC_PI_2] {
                        let end = |angle: f64, k: usize| {
                            let (sin, cos) = (angle + side).sin_cos();
                            let half = band.vertices[k].start_width / 2.0;
                            (x1 + half * cos, y1 + half * sin)
                        };
                        let corners = [(x1, y1), end(before, i), end(next, after)];
                        let left = |k: usize| {
                            let (a, b) = (corners[k], corners[(k + 1) % 3]);
                            let turn = (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
                            turn / (b.0 - a.0).hypot(b.1 - a.1).max(1e-12)
                        };
                        let far = [left(0), left(1), left(2)];
                        let inside = far.iter().all(|d| *d > 0.0) || far.iter().all(|d| *d < 0.0);
                        found.0 += usize::from(inside);
                        found.1 |= inside && far.iter().any(|d| d.abs() < 1e-3);
                    }
                }
                found
            };
            let corner = |dice: &mut Dice| (dice.roll(-15.0, 15.0), dice.roll(-15.0, 15.0));
            let ring = [corner(&mut dice), corner(&mut dice), corner(&mut dice)];
            let mut doc = walls(vec![]);
            reference(
                &mut doc,
                "PLANO",
                vec![on("0", EntityType::LwPolyline(band.clone()))],
            );
            let i = add(
                &mut doc,
                EntityType::Insert(insert("PLANO", "MURO", (0.0, 0.0))),
            );
            clip(&mut doc, i, &ring, Matrix4::identity(), Matrix4::identity());
            let lines = seen(&doc);
            for k in 0..900 {
                let (a, b) = (ring[k / 300], ring[(k / 300 + 1) % 3]);
                let t = ((k % 300) as f64 + 0.5) / 300.0;
                let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                let far = away(&lines, p);
                match over(p) {
                    // Donde la franja se cruza a sí misma no se sabe, y da igual: sus
                    // costados se leen.
                    (_, true) | (2.., _) => {}
                    (1, _) => {
                        inside += 1;
                        assert!(far <= 1e-9, "{round}: falta el borde en {p:?}, a {far}");
                    }
                    _ => {
                        outside += 1;
                        assert!(far > 1e-6, "{round}: sobra el borde en {p:?}");
                    }
                }
            }
        }
        assert!(inside > 2_000 && outside > 20_000, "{inside} {outside}");
    }

    /// Un recorte dentro de otro: se ve lo que queda dentro de los dos.
    #[test]
    fn a_clip_inside_another_leaves_what_both_show() {
        let mut doc = walls(vec![]);
        reference(
            &mut doc,
            "PLANO",
            vec![on("0", line((0.0, 0.0), (100.0, 0.0)))],
        );
        let after = on("OTRA", line((0.0, 1.0), (100.0, 1.0)));
        let members = vec![EntityType::Insert(insert("PLANO", "0", (0.0, 0.0))), after];
        reference(&mut doc, "FUERA", members);
        let inner = doc
            .doc
            .entities()
            .find(|e| matches!(e, EntityType::Insert(_)))
            .unwrap();
        let inner = inner.common().handle;
        let outer = add(
            &mut doc,
            EntityType::Insert(insert("FUERA", "MURO", (0.0, 0.0))),
        );
        let whole = Matrix4::identity();
        clip(&mut doc, inner, &[(10.0, -5.0), (60.0, 5.0)], whole, whole);
        clip(&mut doc, outer, &[(40.0, -5.0), (90.0, 5.0)], whole, whole);
        close_all(extent(&seen(&doc)), [40.0, 0.0, 60.0, 0.0], 1e-9);
        // Lo que sigue en el de afuera lleva solo el suyo.
        let both = read_in(&doc, &["MURO", "OTRA"]).lines;
        assert_eq!(both.len(), 2);
        close_all(extent(&both[1..]), [40.0, 1.0, 90.0, 1.0], 1e-9);
    }

    // --- Coordenadas, unidades y zona ---

    /// Un poco de cada cosa, corrido `by`.
    fn sample(by: Point) -> Vec<EntityType> {
        let at = |x: f64, y: f64| (x + by.0, y + by.1);
        let mut wide = polyline(&[], false);
        for (x, y, bulge) in [(0.0, 0.0, 0.0), (9.0, 1.0, 0.3), (14.0, 6.0, 0.0)] {
            let p = at(x, y);
            wide.add_point_with_bulge(Vector2::new(p.0, p.1), bulge);
        }
        let mut thin = wide.clone();
        wide.constant_width = 0.25;
        thin.vertices[0].bulge = -0.8;
        let mut hatch = Hatch::new();
        let mut path = BoundaryPath::external();
        let ring = [at(3.0, 3.0), at(6.0, 3.0), at(6.0, 7.0)];
        let ring = ring.iter().map(|p| Vector2::new(p.0, p.1)).collect();
        path.add_edge(BoundaryEdge::Polyline(PolylineEdge::new(ring, true)));
        hatch.paths.push(path);
        let center = at(2.0, 2.0);
        let oval = Ellipse::from_center_axes(v3(center.0, center.1), v3(4.0, 3.0), 0.3);
        let turn = arc(at(1.0, 1.0), 12.0, 0.2, 2.9);
        let curve = [at(0.0, 0.0), at(5.0, 9.0), at(9.0, -6.0), at(12.0, 3.0)];
        vec![
            line(at(0.0, 0.0), at(5.0, 1.0)),
            circle(at(1.0, 2.0), 0.1),
            circle(at(1.0, 2.0), 7.0),
            EntityType::Arc(turn),
            EntityType::Ellipse(oval),
            EntityType::LwPolyline(wide),
            EntityType::LwPolyline(thin),
            EntityType::Spline(bezier(curve)),
            EntityType::Hatch(Box::new(hatch)),
        ]
    }

    #[track_caller]
    fn same(a: &[Obstacle], b: &[Obstacle], by: Point, e: f64) {
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(b) {
            assert_eq!(a.points.len(), b.points.len());
            close(a.radius, b.radius, e);
            for (p, q) in a.points.iter().zip(&b.points) {
                close_all([p.0 + by.0, p.1 + by.1], [q.0, q.1], e);
            }
        }
    }

    /// En coordenadas de topografía se lee lo mismo: suelto, dentro de un bloque que
    /// trae las suyas, y en una referencia girada.
    #[test]
    fn far_from_the_origin_it_is_the_same() {
        const FAR: Point = (345_678.0, 6_298_765.0);
        let near = seen(&walls(sample((0.0, 0.0))));
        assert_eq!(near.iter().filter(|o| o.points.len() == 1).count(), 1);
        same(&near, &seen(&walls(sample(FAR))), FAR, 1e-6);
        let zeros = |entities: Vec<EntityType>| entities.into_iter().map(|e| on("0", e)).collect();
        let mut doc = walls(vec![]);
        reference(&mut doc, "PLANO", zeros(sample(FAR)));
        add(
            &mut doc,
            EntityType::Insert(insert("PLANO", "MURO", (0.0, 0.0))),
        );
        same(&near, &seen(&doc), FAR, 1e-6);
        // Girada en torno a un punto de la obra, con la base en ese punto.
        let turned = |base: Point| {
            let mut doc = walls(vec![]);
            block_as(&mut doc, "OBRA", zeros(sample(base)), |record| {
                record.base_point = v3(base.0, base.1);
            });
            let i = insert("OBRA", "MURO", base)
                .with_rotation(0.7)
                .with_scale(1.5, -0.8, 1.0);
            add(&mut doc, EntityType::Insert(i));
            seen(&doc)
        };
        same(&turned((0.0, 0.0)), &turned(FAR), FAR, 1e-6);
    }

    /// Un dibujo en milímetros, en centímetros, en pulgadas o en pies da lo mismo, en
    /// metros.
    #[test]
    fn the_units_of_the_drawing_count() {
        let metres = walls(sample((20.0, 30.0)));
        let metres = seen(&metres);
        for unit in [0.001, 0.01, 0.0254, 0.3048] {
            let mut doc = walls(vec![]);
            let members = sample((20.0, 30.0))
                .into_iter()
                .map(|e| on("0", e))
                .collect();
            block(&mut doc, "EN METROS", members);
            let i = insert("EN METROS", "MURO", (0.0, 0.0)).with_uniform_scale(1.0 / unit);
            add(&mut doc, EntityType::Insert(i));
            let r = read(&doc.doc, &["MURO".to_string()], unit, ALL);
            same(&metres, &r.lines, (0.0, 0.0), 1e-9);
            // La zona va en metros.
            let zone = [20.9, 31.9, 21.1, 32.1];
            let near = read(&doc.doc, &["MURO".to_string()], unit, zone).lines;
            assert!(near.iter().any(|o| o.points.len() == 1), "{unit}: el poste");
            assert!(near.len() < metres.len(), "{unit}");
        }
    }

    /// Lo que queda fuera de la zona se descarta, objeto por objeto y tramo por tramo;
    /// lo que la cruza o la toca, no.
    #[test]
    fn what_is_out_of_the_zone_is_left_out() {
        let vertices: Vec<_> = (0..10_000).map(|k| (f64::from(k), 5.0, 0.0)).collect();
        let doc = walls(vec![
            line((1.0, 1.0), (2.0, 2.0)),
            line((200.0, 1.0), (201.0, 2.0)),
            line((-1e6, 3.0), (1e6, 3.0)),
            line((-5.0, 10.0), (50.0, 10.0)),
            EntityType::LwPolyline(polyline(&vertices, false)),
            circle((5.0, 500.0), 0.1),
            circle((10.2, 5.0), 0.25),
            circle((5.0, 1e4 + 7.0), 1e4),
        ]);
        let r = read(&doc.doc, &["MURO".to_string()], 1.0, [0.0, 0.0, 10.0, 10.0]);
        let lines = r.lines;
        assert!(away(&lines, (1.5, 1.5)) <= 1e-9 && away(&lines, (5.0, 3.0)) <= 1e-9);
        assert!(away(&lines, (5.0, 10.0)) <= 1e-9, "justo en el borde");
        assert!(away(&lines, (5.0, 5.0)) <= 1e-9 && away(&lines, (5.0, 7.0)) <= 1e-9);
        assert!(away(&lines, (10.2, 5.0)) < 0.0, "el poste que asoma");
        assert!(lines.iter().all(|o| o.points[0] != (200.0, 1.0)));
        let points: usize = lines.iter().map(|o| o.points.len()).sum();
        assert!(points < 80, "{points}");
    }

    /// Una curva desmedida, como la de un plano en milímetros leído en metros, no se
    /// divide en millones de rectos; si no alcanza la flecha, su radio lo dice.
    #[test]
    fn an_enormous_curve_is_divided_within_reason() {
        let doc = walls(vec![circle((-1e9, 0.0), 1e9)]);
        let r = read(
            &doc.doc,
            &["MURO".to_string()],
            1.0,
            [-10.0, -10.0, 10.0, 10.0],
        );
        assert!(away(&r.lines, (0.0, 0.0)) <= 1e-6);
        assert!(r.lines.iter().map(|o| o.points.len()).sum::<usize>() < 100);
        // En medio de uno de sus rectos, de 31 km, la curva pasa a 12 cm de él.
        let half: f64 = PI / 200_000.0;
        let p = (-2e9 * (half / 2.0).sin().powi(2), 1e9 * half.sin());
        let zone = [p.0 - 10.0, p.1 - 10.0, p.0 + 10.0, p.1 + 10.0];
        let lines = read(&doc.doc, &["MURO".to_string()], 1.0, zone).lines;
        assert!(lines[0].radius > 0.12 && away(&lines, p) <= 1e-6);
    }

    // --- Lo que no se puede leer ---

    #[test]
    fn what_cannot_be_read_is_counted() {
        let edge = |a: Point, b: Point| {
            BoundaryEdge::Line(LineEdge {
                start: Vector2::new(a.0, a.1),
                end: Vector2::new(b.0, b.1),
            })
        };
        let mut torn = Hatch::new();
        let mut path = BoundaryPath::external();
        path.add_edge(edge((0.0, 0.0), (9.0, 0.0)));
        path.add_edge(BoundaryEdge::Spline(SplineEdge {
            degree: 3,
            rational: false,
            periodic: false,
            knots: vec![0.0, 1.0],
            control_points: vec![v3(9.0, 0.0); 4],
            fit_points: Vec::new(),
            start_tangent: Vector2::new(0.0, 0.0),
            end_tangent: Vector2::new(0.0, 0.0),
        }));
        path.add_edge(edge((9.0, 9.0), (0.0, 0.0)));
        torn.paths.push(path);
        // Una malla guardada como polilínea no es la línea que une sus vértices.
        let mesh = |flags: PolylineFlags| {
            let mut p = Polyline::from_points(vec![v3(0.0, 0.0), v3(5.0, 50.0), v3(9.0, 0.0)]);
            p.flags = flags;
            EntityType::Polyline(p)
        };
        for flags in [PolylineFlags::POLYGON_MESH, PolylineFlags::POLYFACE_MESH] {
            let r = read_in(&walls(vec![mesh(flags)]), &["MURO"]);
            assert_eq!((r.lines.len(), r.unread), (0, 1));
        }
        // Una multilínea con un dato que no es un número, tampoco.
        for (place, cut) in [(f64::NAN, 1.0), (0.0, f64::NAN), (f64::INFINITY, 1.0)] {
            let mut m = MLine::from_points(&[v3(0.0, 0.0), v3(10.0, 0.0)]);
            m.vertices[1].position.x = 10.0 + place;
            m.vertices[0].segments[0].parameters = vec![0.5, 0.0, cut];
            assert_eq!(
                read_in(&walls(vec![EntityType::MLine(m)]), &["MURO"]).unread,
                1
            );
        }
        // Ni un poste sin lugar.
        for x in [f64::NAN, f64::INFINITY] {
            let r = read_in(&walls(vec![circle((x, 0.0), 0.1)]), &["MURO"]);
            assert_eq!((r.lines.len(), r.unread), (0, 1));
        }
        let mut broken = bezier([(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0)]);
        broken.knots.truncate(3);
        let mut doc = walls(vec![
            EntityType::Unknown(UnknownEntity::new("ACAD_PROXY_ENTITY")),
            EntityType::Solid3D(Solid3D::new()),
            EntityType::Spline(broken),
            line((0.0, 0.0), (f64::NAN, 1.0)),
            EntityType::Hatch(Box::new(torn)),
        ]);
        let r = read_in(&doc, &["MURO"]);
        assert_eq!((r.unread, r.missing.len()), (5, 0));
        // Lo que sí se entiende del sombreado, se lee.
        assert!(away(&r.lines, (4.0, 0.0)) <= 1e-9 && away(&r.lines, (4.0, 4.0)) <= 1e-9);
        // Los textos y los puntos no son obstáculos, y no hay que avisar de ellos. Lo
        // que está en otra capa o no se ve, tampoco.
        let text = Text::with_value("MURO", v3(0.0, 0.0));
        let point = codec::entities::Point::at(v3(1.0, 1.0));
        for entity in [EntityType::Text(text), EntityType::Point(point)] {
            add(&mut doc, on("MURO", entity));
        }
        let strange = || EntityType::Unknown(UnknownEntity::new("COSA"));
        add(&mut doc, on("OTRA", strange()));
        let mut hidden = on("MURO", strange());
        hidden.common_mut().invisible = true;
        add(&mut doc, hidden);
        assert_eq!(read_in(&doc, &["MURO"]).unread, 5);
        // Uno dentro de un bloque puesto tres veces es un objeto.
        let mut doc = walls(vec![]);
        block(&mut doc, "MARCA", vec![on("0", strange())]);
        for x in 0..3 {
            add(
                &mut doc,
                EntityType::Insert(insert("MARCA", "MURO", (f64::from(x), 0.0))),
            );
        }
        let r = read_in(&doc, &["MURO"]);
        assert_eq!((r.lines.len(), r.unread, r.missing.len()), (0, 1, 0));
    }

    /// De una imagen se sabe dónde está: si no toca la zona, no hay de qué avisar.
    #[test]
    fn an_image_out_of_the_zone_is_not_unread() {
        let image = RasterImage::with_size("foto.png", v3(100.0, 100.0), 10.0, 10.0, 50.0, 50.0);
        let mut doc = walls(vec![EntityType::RasterImage(image.clone())]);
        block(
            &mut doc,
            "FOTO",
            vec![on("0", EntityType::RasterImage(image))],
        );
        let unread =
            |doc: &FakeDoc, zone: [f64; 4]| read(&doc.doc, &["MURO".to_string()], 1.0, zone).unread;
        assert_eq!(unread(&doc, [0.0, 0.0, 90.0, 90.0]), 0);
        assert_eq!(unread(&doc, [140.0, 140.0, 190.0, 190.0]), 1);
        let i = insert("FOTO", "MURO", (0.0, 0.0)).with_rotation(PI);
        add(&mut doc, EntityType::Insert(i));
        assert_eq!(unread(&doc, [-110.0, -110.0, -105.0, -105.0]), 1);
        assert_eq!(unread(&doc, [0.0, 0.0, 90.0, 90.0]), 0);
    }

    // --- Las capas ---

    /// Se ofrecen las capas con alguna línea a la vista, en orden, con el nombre que
    /// tienen en el dibujo.
    #[test]
    fn the_layers_offered_have_lines_in_sight() {
        let mut doc = walls(vec![line((0.0, 0.0), (1.0, 0.0))]);
        for (name, off, frozen) in [
            ("Muro", false, false),
            ("ejes", false, false),
            ("Soleras", false, false),
            ("Apagada", true, false),
            ("Congelada", false, true),
            ("Vacía", false, false),
            ("Textos", false, false),
            ("Rara", false, false),
            ("Definida", false, false),
        ] {
            state(&mut doc, name, off, frozen);
        }
        for layer in ["SOLERAS", "EJES", "APAGADA", "CONGELADA"] {
            add(&mut doc, on(layer, line((0.0, 1.0), (1.0, 1.0))));
        }
        add(
            &mut doc,
            on(
                "Textos",
                EntityType::Text(Text::with_value("A", v3(0.0, 0.0))),
            ),
        );
        add(
            &mut doc,
            on("Rara", EntityType::Unknown(UnknownEntity::new("COSA"))),
        );
        add(&mut doc, on("Punto", line((3.0, 3.0), (3.0, 3.0))));
        block(
            &mut doc,
            "SUELTO",
            vec![on("Definida", line((0.0, 0.0), (1.0, 0.0)))],
        );
        block(
            &mut doc,
            "PUESTO",
            vec![on("0", line((0.0, 0.0), (1.0, 0.0)))],
        );
        for x in 0..3 {
            add(
                &mut doc,
                EntityType::Insert(insert("PUESTO", "Bloques", (f64::from(x), 0.0))),
            );
        }
        let mut own = line((0.0, 5.0), (1.0, 5.0));
        crate::draw::tag(
            own.common_mut(),
            crate::draw::LAYER_BODY,
            Color::ByLayer,
            "T1",
        );
        add(&mut doc, own);
        assert_eq!(layers(&doc.doc), ["Bloques", "ejes", "Muro", "Soleras"]);
        assert!(layers(&FakeDoc::default().doc).is_empty());
    }

    /// Lo que un recorte esconde entero no se ofrece.
    #[test]
    fn a_layer_hidden_by_the_clip_is_not_offered() {
        let (mut doc, h, inverse) = turned(vec![
            on("PLANO|CERCA", line((0.0, 0.0), (1.0, 0.0))),
            on("PLANO|LEJOS", line((900.0, 0.0), (901.0, 0.0))),
        ]);
        assert_eq!(layers(&doc.doc), ["PLANO|CERCA", "PLANO|LEJOS"]);
        clip(
            &mut doc,
            h,
            &[(80.0, 40.0), (120.0, 60.0)],
            inverse,
            Matrix4::identity(),
        );
        assert_eq!(layers(&doc.doc), ["PLANO|CERCA"]);
        // Y si ya estaba elegida, se dice, como una apagada: nada de ella se compara.
        let r = read_in(&doc, &["PLANO|CERCA", "PLANO|LEJOS"]);
        assert_eq!((r.lines.len(), r.unread), (1, 0));
        assert_eq!(r.missing, ["PLANO|LEJOS"]);
        // Fuera de la zona sigue estando a la vista.
        let near = [500.0, 500.0, 510.0, 510.0];
        let r = read(&doc.doc, &["PLANO|CERCA".to_string()], 1.0, near);
        assert_eq!((r.lines.len(), r.missing.len()), (0, 0));
        // Otra inserción del mismo bloque, sin recorte, la muestra.
        add(
            &mut doc,
            EntityType::Insert(insert("PLANO", "MURO", (0.0, 0.0))),
        );
        assert_eq!(layers(&doc.doc), ["PLANO|CERCA", "PLANO|LEJOS"]);
        assert!(read_in(&doc, &["PLANO|LEJOS"]).missing.is_empty());
        // Un relleno que tapa el recorte se ve, aunque su contorno quede afuera; de lo que
        // no se puede leer no se sabe, y ya se cuenta.
        let mut hatch = Hatch::new();
        let mut path = BoundaryPath::external();
        path.edges.push(square(50.0));
        hatch.paths.push(path);
        let (mut doc, h, inverse) = turned(vec![
            on("PLANO|FONDO", EntityType::Hatch(Box::new(hatch))),
            on(
                "PLANO|RARA",
                EntityType::Unknown(UnknownEntity::new("COSA")),
            ),
        ]);
        let corners = [(80.0, 40.0), (120.0, 60.0)];
        clip(&mut doc, h, &corners, inverse, Matrix4::identity());
        let r = read_in(&doc, &["PLANO|FONDO", "PLANO|RARA"]);
        assert_eq!((r.missing.len(), r.unread), (0, 1));
        assert!(!r.lines.is_empty());
        assert_eq!(layers(&doc.doc), ["PLANO|FONDO"]);
    }

    // --- Elegir en el dibujo ---

    #[test]
    fn the_layer_of_what_was_touched() {
        let mut doc = walls(vec![]);
        state(&mut doc, "Muro", false, false);
        let h = add(&mut doc, on("MURO", line((0.0, 0.0), (10.0, 0.0))));
        assert_eq!(layer_at(&doc.doc, h, (5.0, 0.0)).as_deref(), Some("Muro"));
        assert_eq!(layer_at(&doc.doc, Handle::new(0xBEEF), (5.0, 0.0)), None);
        let mut own = line((0.0, 5.0), (1.0, 5.0));
        crate::draw::tag(own.common_mut(), "MURO", Color::ByLayer, "T1");
        let own = add(&mut doc, own);
        assert_eq!(layer_at(&doc.doc, own, (0.5, 5.0)), None);

        // Dentro de una referencia, la línea más cercana al clic: también la de otra
        // que esté dentro de ella.
        let (mut doc, h) = with_references();
        for (x, y, layer) in [
            (4.0, 0.01, "PLANO|SOLERA"),
            (10.0, 0.6, "PLANO|MURO"),
            (10.08, 3.0, "PLANO|POSTES|POSTE"),
        ] {
            let found = layer_at(&doc.doc, h, in_the_plan(x, y));
            assert_eq!(found.as_deref(), Some(layer), "({x}, {y})");
        }
        // Lo que no se ve no se toca: apagada la solera, lo más cercano es otra cosa.
        state(&mut doc, "PLANO|SOLERA", true, false);
        let found = layer_at(&doc.doc, h, in_the_plan(9.0, 0.0));
        assert_eq!(found.as_deref(), Some("PLANO|MURO"));
    }

    /// Dos soleras en arco a 15 cm una de la otra, en un plano en milímetros y lejos
    /// del origen: el clic distingue cuál es.
    #[test]
    fn the_layer_of_two_curves_side_by_side() {
        for unit in [1.0, 1000.0] {
            let mut doc = walls(vec![]);
            let at = (345_678.0 * unit, 6_298_765.0 * unit);
            let ring = |layer: &str, r: f64| on(layer, circle(at, r * unit));
            block(
                &mut doc,
                "ROTONDA",
                vec![ring("ADENTRO", 50.0), ring("AFUERA", 50.15)],
            );
            let i = insert("ROTONDA", "0", (0.0, 0.0));
            let h = add(&mut doc, EntityType::Insert(i));
            for k in 0..50 {
                let (sin, cos) = (0.123 + 0.1 * f64::from(k)).sin_cos();
                for (r, layer) in [(50.05, "ADENTRO"), (50.1, "AFUERA")] {
                    let p = (at.0 + r * unit * cos, at.1 + r * unit * sin);
                    assert_eq!(
                        layer_at(&doc.doc, h, p).as_deref(),
                        Some(layer),
                        "{unit}, {k}"
                    );
                }
            }
        }
    }

    /// Una spline recta no se aparta de su cuerda más que el redondeo: se parte en lo
    /// pedido, y no hasta que sus puntos se confunden. Lejos del origen, y más en
    /// milímetros, eso colgaba el clic en el bloque que la trae.
    #[test]
    fn a_straight_spline_is_split_no_further_than_asked() {
        for unit in [1.0, 1000.0] {
            let straight = |long: f64| {
                let at = |t: f64| (345_678.123 + long * t, 6_298_765.432 + 0.33 * long * t);
                let fit_points = [at(0.0), at(1.0)].map(|p| v3(p.0 * unit, p.1 * unit));
                EntityType::Spline(Spline {
                    fit_points: fit_points.to_vec(),
                    ..Spline::new()
                })
            };
            let place = Place::new(&Transform::identity(), 1.0);
            for n in [8, 512] {
                let doc = CadDocument::new();
                let (strokes, _) =
                    curves::strokes(&doc, &straight(0.02), &place, ALL, Fine::Parts(n));
                let parts: usize = strokes.iter().map(|s| s.points.len() - 1).sum();
                assert_eq!(parts, n, "{unit}");
            }
            let mut doc = walls(vec![]);
            block(&mut doc, "CALLE", vec![on("0", straight(30.0))]);
            let calle = EntityType::Insert(insert("CALLE", "MURO", (0.0, 0.0)));
            let h = add(&mut doc, calle);
            let click = (345_688.0 * unit, 6_298_769.0 * unit);
            assert_eq!(layer_at(&doc.doc, h, click).as_deref(), Some("MURO"));
        }
        // El costado de un tramo que se angosta y casi no curva se mide desde un centro a
        // miles de kilómetros: su redondeo es mayor, y tampoco se persigue sin fin.
        let mut arrow = polyline(&[(0.0, 0.0, 1.1e-9), (20.0, 5.0, 0.0)], false);
        arrow.vertices[0].start_width = 0.5;
        let arrow = EntityType::LwPolyline(arrow);
        let place = Place::new(&Transform::identity(), 1.0);
        let (strokes, _) =
            curves::strokes(&CadDocument::new(), &arrow, &place, ALL, Fine::Parts(512));
        let parts: usize = strokes.iter().map(|s| s.points.len() - 1).sum();
        assert!(parts < 500_000, "{parts}");
    }

    // --- Guardado, y tiempos ---

    /// Lo mismo se lee después de guardar el dibujo en DWG o en DXF y abrirlo.
    #[test]
    fn the_same_is_read_after_saving() {
        let mut doc = walls(sample((345_678.0, 6_298_765.0)));
        state(&mut doc, "MURO", false, false);
        let mut style = MLineStyle::new("Muro 20");
        style.add_element(MLineStyleElement::new(0.1));
        style.add_element(MLineStyleElement::new(-0.1));
        style.flags.start_square_cap = true;
        style.handle = doc.doc.allocate_handle();
        let mut m = MLine::from_points(&[v3(0.0, 0.0), v3(10.0, 0.0), v3(10.0, 10.0)]);
        (m.style_name, m.style_handle) = (style.name.clone(), Some(style.handle));
        doc.doc
            .objects
            .insert(style.handle, ObjectType::MLineStyle(style));
        add(&mut doc, on("MURO", EntityType::MLine(m)));
        let mut control = Vertex2D::new(v3(500.0, 500.0));
        control.flags = VertexFlags::SPLINE_CONTROL;
        let mut heavy = Polyline2D::new();
        heavy.add_vertex(control);
        for (x, y) in [(0.0, 0.0), (5.0, 1.0), (9.0, 4.0)] {
            let mut v = Vertex2D::new(v3(x, y));
            v.flags = VertexFlags::SPLINE_VERTEX;
            heavy.add_vertex(v);
        }
        add(&mut doc, on("MURO", EntityType::Polyline2D(heavy)));
        block(
            &mut doc,
            "CASA",
            sample((1.0, 1.0)).into_iter().map(|e| on("0", e)).collect(),
        );
        let i = insert("CASA", "MURO", (40.0, 7.0))
            .with_scale(-2.0, 3.0, 1.0)
            .with_rotation(FRAC_PI_4);
        let h = add(&mut doc, EntityType::Insert(i));
        // Con la identidad por inversa, el borde está en las coordenadas del bloque.
        clip(
            &mut doc,
            h,
            &[(-5.0, -5.0), (8.0, 6.0)],
            Matrix4::identity(),
            Matrix4::identity(),
        );
        let before = seen(&doc);
        assert!(before.len() > 15, "{}", before.len());
        for (format, saved) in [("DWG", doc.saved()), ("DXF", doc.saved_dxf())] {
            let again = FakeDoc {
                doc: saved,
                ..FakeDoc::default()
            };
            let after = seen(&again);
            close(long(&before), long(&after), 1e-5);
            for (a, b) in [(&before, &after), (&after, &before)] {
                for p in a.iter().flat_map(|o| &o.points) {
                    let far = away(b, *p);
                    assert!(far <= 1e-6, "{format}: {p:?} queda a {far}");
                }
            }
        }
    }

    /// Cuánto tarda leer un plano grande, con sus bloques.
    #[test]
    #[ignore]
    fn times() {
        for n in [100_000usize, 300_000] {
            let mut doc = walls(vec![]);
            for name in (0..60).map(|k| format!("CAPA {k}")).chain(["MURO".into()]) {
                state(&mut doc, &name, false, false);
            }
            block(
                &mut doc,
                "ARBOL",
                vec![
                    on("0", circle((0.0, 0.0), 2.0)),
                    on("CAPA 7", circle((0.0, 0.0), 0.2)),
                ],
            );
            for k in 0..n {
                let at = ((k % 1000) as f64 * 2.0, (k / 1000) as f64 * 3.0);
                let layer = if k % 10 == 0 {
                    "MURO".into()
                } else {
                    format!("CAPA {}", k % 60)
                };
                let entity = match k % 7 {
                    0 | 1 => line(at, (at.0 + 1.5, at.1 + 0.4)),
                    2 => circle(at, 1.0),
                    3 => EntityType::Arc(arc(at, 5.0, 0.0, 2.0)),
                    4 => EntityType::Insert(insert("ARBOL", &layer, at)),
                    _ => {
                        let v = |k: u32| (at.0 + f64::from(k), at.1 + f64::from(k % 3), 0.1);
                        EntityType::LwPolyline(polyline(&(0..12).map(v).collect::<Vec<_>>(), false))
                    }
                };
                let entity = match entity {
                    EntityType::Insert(_) => entity,
                    other => on(&layer, other),
                };
                add(&mut doc, entity);
            }
            let time = |f: &dyn Fn() -> usize| {
                let mut best = f64::MAX;
                let mut found = 0;
                for _ in 0..3 {
                    let started = std::time::Instant::now();
                    found = f();
                    best = best.min(started.elapsed().as_secs_f64() * 1e3);
                }
                format!("{best:.1} ms ({found})")
            };
            let one = ["MURO".to_string()];
            let all: Vec<String> = layers(&doc.doc);
            let near = [500.0, 50.0, 700.0, 150.0];
            let i = doc
                .doc
                .entities()
                .find(|e| matches!(e, EntityType::Insert(_)))
                .unwrap();
            let (h, p) = (i.common().handle, (0.0, 0.0));
            println!(
                "{n} objetos: capas {}; una capa entera {}; una capa en 200 × 100 m {}; las \
                 61 en 200 × 100 m {}; las 61 enteras {}; el clic {}",
                time(&|| layers(&doc.doc).len()),
                time(&|| read(&doc.doc, &one, 1.0, ALL).lines.len()),
                time(&|| read(&doc.doc, &one, 1.0, near).lines.len()),
                time(&|| read(&doc.doc, &all, 1.0, near).lines.len()),
                time(&|| read(&doc.doc, &all, 1.0, ALL).lines.len()),
                time(&|| usize::from(layer_at(&doc.doc, h, p).is_some())),
            );
        }
    }
}
