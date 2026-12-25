//! Lo que Steerline usa del dibujo abierto, en un trait propio y estrecho:
//! lo implementa el anfitrión (`dyn HostApi`) y, en las pruebas, un dibujo en
//! memoria.
use crate::store::XRecordStore;
use codec::xdata::ExtendedDataRecord;
use codec::{Document, EntityType, Handle};
use ocs_plugin_api::host::{HostApi, HostSettingValue, LayerConfig};
use std::path::PathBuf;

/// Las llamadas al dibujo que hacen dibujar, recargar y guardar una
/// trayectoria. Los registros (XRECORD) vienen de `XRecordStore`.
pub trait Doc: XRecordStore {
    fn document(&self) -> &Document;
    /// `INSUNITS` del dibujo.
    fn insunits(&self) -> i16;
    /// El archivo del dibujo, si ya tiene uno.
    fn path(&self) -> Option<PathBuf>;
    fn add_layer(&mut self, config: LayerConfig);
    fn add_entities(&mut self, entities: Vec<EntityType>) -> Vec<Handle>;
    /// Quita las entidades `handles` de una sola vez, y dice si quitó cada una. De a una,
    /// OCS recorre el dibujo entero con cada una.
    fn remove_entities(&mut self, handles: Vec<Handle>) -> Vec<bool>;
    /// Pone `record` en la entidad y registra su aplicación en la tabla APPID.
    fn write_record(&mut self, handle: Handle, record: ExtendedDataRecord) -> bool;
    fn begin_undo_group(&mut self, label: &str);
    fn end_undo_group(&mut self);
    /// Marca el dibujo como modificado, para que OCS pida guardarlo.
    fn mark_modified(&mut self);
    fn push_error(&mut self, msg: &str);
    /// Las entidades seleccionadas en la pestaña, en orden. OCS no se las
    /// pasa a un comando de complemento: un comando que acepta lo que se
    /// eligió antes de empezarlo las lee al empezar.
    fn selection(&self) -> Vec<Handle>;
}

impl Doc for dyn HostApi + '_ {
    fn document(&self) -> &Document {
        HostApi::document(self)
    }
    fn insunits(&self) -> i16 {
        match HostApi::system_variable(self, "INSUNITS") {
            Some(HostSettingValue::Number(n)) if n.is_finite() => n as i16,
            Some(HostSettingValue::Text(t)) if t.trim().parse::<i16>().is_ok() => {
                t.trim().parse().unwrap_or_default()
            }
            _ => HostApi::document(self).header.insertion_units,
        }
    }
    fn path(&self) -> Option<PathBuf> {
        HostApi::document_path(self, HostApi::tab_id(self))
    }
    fn add_layer(&mut self, config: LayerConfig) {
        HostApi::add_layer(self, config);
    }
    fn add_entities(&mut self, entities: Vec<EntityType>) -> Vec<Handle> {
        HostApi::add_entities(self, entities)
    }
    fn remove_entities(&mut self, handles: Vec<Handle>) -> Vec<bool> {
        HostApi::remove_entities(self, handles)
    }
    fn write_record(&mut self, handle: Handle, record: ExtendedDataRecord) -> bool {
        HostApi::write_record(self, handle, record)
    }
    fn begin_undo_group(&mut self, label: &str) {
        HostApi::begin_undo_group(self, label);
    }
    fn end_undo_group(&mut self) {
        HostApi::end_undo_group(self);
    }
    fn mark_modified(&mut self) {
        HostApi::set_dirty(self);
    }
    fn push_error(&mut self, msg: &str) {
        HostApi::push_error(self, msg);
    }
    fn selection(&self) -> Vec<Handle> {
        HostApi::selection(self)
    }
}

/// Lo que distingue el dibujo de una pestaña de otro que OCS cargue en la
/// misma pestaña: OCS abre un archivo en la pestaña vacía, sin guardar y sin
/// cambios que esté activa, y la pestaña conserva su id. Se compara el
/// archivo, las unidades (`INSUNITS`) y la huella y la fecha de creación
/// que el dibujo trae en su cabecera (`FINGERPRINTGUID`, `TDCREATE`).
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingId {
    path: Option<PathBuf>,
    insunits: i16,
    fingerprint: String,
    created: u64,
}

impl DrawingId {
    pub fn of<D: Doc + ?Sized>(doc: &D) -> DrawingId {
        let header = &doc.document().header;
        DrawingId {
            path: doc.path(),
            insunits: doc.insunits(),
            fingerprint: header.fingerprint_guid.clone(),
            created: header.create_date_julian.to_bits(),
        }
    }
}

/// Dibujo en memoria para las pruebas: un `Document` de verdad, con sus
/// diccionarios y su tabla APPID.
#[cfg(test)]
pub mod fake {
    use super::*;
    use codec::objects::{Dictionary, ObjectType, XRecord, XRecordEntry};
    use codec::tables::{AppId, Layer, LineType, LineTypeElement};
    use codec::{Dwg, Dxf, Format};

    pub struct FakeDoc {
        pub doc: Document,
        pub errors: Vec<String>,
        /// Etiquetas de los grupos de deshacer abiertos, en orden.
        pub undo_groups: Vec<String>,
        /// Grupos abiertos y aún sin cerrar.
        pub open_groups: usize,
        /// Si es `true`, crear o actualizar un registro falla.
        pub refuse_records: bool,
        /// Si es `Some(n)`, cada `add_entities` acepta solo las `n` primeras
        /// entidades; las demás vuelven con handle nulo.
        pub accept_only: Option<usize>,
        /// Si es `true`, `remove_entities` rechaza quitar cualquier entidad.
        pub refuse_removals: bool,
        /// Cuántas veces se le pidió quitar entidades: con cada una, OCS recorre el
        /// dibujo entero.
        pub removals: usize,
        /// El archivo del dibujo; `None` mientras no se ha guardado.
        pub path: Option<std::path::PathBuf>,
        /// Si se marcó el dibujo como modificado (`Doc::mark_modified`). Como
        /// el peor anfitrión posible, escribir un registro no lo marca solo.
        pub modified: bool,
        /// Lo seleccionado en la pestaña, en orden (`Doc::selection`).
        pub selected: Vec<Handle>,
        /// Con `true`, cada grupo de deshacer guarda el dibujo como estaba
        /// al abrirse, para `undo`.
        pub undoable: bool,
        /// El dibujo al abrirse cada grupo de deshacer, con `undoable`.
        pub before_groups: Vec<Document>,
        /// El dibujo antes de cada `undo` que no se ha rehecho.
        pub undone: Vec<Document>,
        /// Cuántas veces se le preguntaron las unidades: cada consulta le renueva
        /// a un complemento el plazo que le da OCS.
        pub asked: std::cell::Cell<usize>,
    }

    impl Default for FakeDoc {
        fn default() -> Self {
            Self {
                doc: Document::new(),
                errors: Vec::new(),
                undo_groups: Vec::new(),
                open_groups: 0,
                refuse_records: false,
                accept_only: None,
                refuse_removals: false,
                removals: 0,
                path: None,
                modified: false,
                selected: Vec::new(),
                undoable: false,
                before_groups: Vec::new(),
                undone: Vec::new(),
                asked: std::cell::Cell::new(0),
            }
        }
    }

    impl FakeDoc {
        pub fn with_insunits(insunits: i16) -> Self {
            let mut fake = Self::default();
            fake.doc.header.insertion_units = insunits;
            fake
        }

        /// Lo que hace OCS al abrir `file` con esta pestaña vacía y sin
        /// cambios: el dibujo de la pestaña pasa a ser el del archivo, que
        /// trae su propia cabecera, y la pestaña conserva su id.
        pub fn open_in_this_tab(&mut self, file: &str, insunits: i16) {
            let mut doc = Document::new();
            doc.header.insertion_units = insunits;
            doc.header.fingerprint_guid = format!("{{{file}}}");
            doc.header.create_date_julian = 2_460_000.5;
            self.doc = doc;
            self.path = Some(file.into());
        }

        fn dictionary_at(&mut self, path: &[&str]) -> Handle {
            let mut owner = self.doc.ensure_named_objects_dictionary();
            for name in path {
                let existing = match self.doc.objects.get(&owner) {
                    Some(ObjectType::Dictionary(d)) => d.get(name),
                    _ => None,
                };
                owner = match existing {
                    Some(h) => h,
                    None => {
                        let h = self.doc.allocate_handle();
                        let mut d = Dictionary::new();
                        d.handle = h;
                        d.owner = owner;
                        self.doc.objects.insert(h, ObjectType::Dictionary(d));
                        if let Some(ObjectType::Dictionary(parent)) =
                            self.doc.objects.get_mut(&owner)
                        {
                            parent.add_entry(*name, h);
                        }
                        h
                    }
                };
            }
            owner
        }

        fn dictionary(&self, path: &[&str]) -> Option<&Dictionary> {
            let mut at = self.doc.header.named_objects_dict_handle;
            for part in path {
                match self.doc.objects.get(&at) {
                    Some(ObjectType::Dictionary(d)) => at = d.get(part)?,
                    _ => return None,
                }
            }
            match self.doc.objects.get(&at) {
                Some(ObjectType::Dictionary(d)) => Some(d),
                _ => None,
            }
        }

        fn record_handle(&self, path: &[&str], name: &str) -> Option<Handle> {
            self.dictionary(path)?.get(name)
        }

        /// El dibujo tal como queda al guardarlo en DWG y volver a abrirlo.
        pub fn saved(&self) -> Document {
            let dir = std::env::temp_dir().join(format!(
                "steerline-fake-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            std::fs::create_dir_all(&dir).unwrap();
            let file = dir.join("t.dwg");
            let (bytes, _) = Dwg.write(&self.doc).unwrap();
            std::fs::write(&file, bytes).unwrap();
            let read = codec::DwgReader::from_file(&file).and_then(|mut r| r.read());
            std::fs::remove_dir_all(&dir).ok();
            read.unwrap()
        }

        /// Pega una copia de la entidad `handle`, con su XDATA, como un copiar
        /// y pegar dentro del dibujo o desde otro; devuelve el handle nuevo.
        pub fn paste(&mut self, handle: u64) -> Handle {
            let mut copy = self.doc.get_entity(Handle::new(handle)).unwrap().clone();
            copy.common_mut().handle = Handle::NULL;
            let pasted = self.doc.add_entity(copy).unwrap();
            assert_ne!(
                pasted,
                Handle::new(handle),
                "la copia tiene su propio handle"
            );
            assert_eq!(
                self.doc.get_entity(pasted).and_then(crate::store::id_of),
                self.doc
                    .get_entity(Handle::new(handle))
                    .and_then(crate::store::id_of),
                "la copia lleva el id de la trayectoria"
            );
            pasted
        }

        /// El dibujo tal como queda al guardarlo en DXF y volver a abrirlo.
        pub fn saved_dxf(&self) -> Document {
            let (bytes, _) = Dxf.write(&self.doc).unwrap();
            let (read, _) = Dxf.read(&bytes).unwrap();
            read
        }

        pub fn record_count(&self) -> usize {
            self.dictionary(&["STEERLINE", "TRAJECTORIES"])
                .map(|d| d.entries.len())
                .unwrap_or(0)
        }

        /// Un `UNDO` de OCS, con `undoable`: el dibujo vuelve a como estaba al
        /// abrirse el último grupo de deshacer.
        pub fn undo(&mut self) {
            if let Some(doc) = self.before_groups.pop() {
                self.undone.push(std::mem::replace(&mut self.doc, doc));
            }
        }

        /// Un `REDO` de OCS: repone lo que quitó el último `undo`. Un cambio nuevo
        /// lo impide.
        pub fn redo(&mut self) {
            if let Some(doc) = self.undone.pop() {
                self.before_groups
                    .push(std::mem::replace(&mut self.doc, doc));
            }
        }
    }

    impl XRecordStore for FakeDoc {
        fn create(
            &mut self,
            path: &[&str],
            name: &str,
            entries: Vec<XRecordEntry>,
        ) -> Result<(), String> {
            if self.refuse_records {
                return Err("registro rechazado".into());
            }
            if self.record_handle(path, name).is_some() {
                return Err("ya existe".into());
            }
            let owner = self.dictionary_at(path);
            let h = self.doc.allocate_handle();
            let mut x = XRecord::named(name);
            x.handle = h;
            x.owner = owner;
            for e in entries {
                x.add_entry(e);
            }
            self.doc.objects.insert(h, ObjectType::XRecord(x));
            if let Some(ObjectType::Dictionary(d)) = self.doc.objects.get_mut(&owner) {
                d.add_entry(name, h);
            }
            Ok(())
        }
        fn read(&self, path: &[&str], name: &str) -> Result<Vec<XRecordEntry>, String> {
            let h = self.record_handle(path, name).ok_or("no existe")?;
            match self.doc.objects.get(&h) {
                Some(ObjectType::XRecord(x)) => Ok(x.entries.clone()),
                _ => Err("no es un XRECORD".into()),
            }
        }
        fn update(
            &mut self,
            path: &[&str],
            name: &str,
            entries: Vec<XRecordEntry>,
        ) -> Result<(), String> {
            if self.refuse_records {
                return Err("registro rechazado".into());
            }
            let h = self.record_handle(path, name).ok_or("no existe")?;
            match self.doc.objects.get_mut(&h) {
                Some(ObjectType::XRecord(x)) => {
                    x.entries = entries;
                    Ok(())
                }
                _ => Err("no es un XRECORD".into()),
            }
        }
        fn list(&self, path: &[&str]) -> Result<Vec<String>, String> {
            let d = self.dictionary(path).ok_or("no existe")?;
            Ok(d.entries.iter().map(|(name, _)| name.clone()).collect())
        }
        fn delete(&mut self, path: &[&str], name: &str) -> Result<(), String> {
            if self.refuse_records {
                return Err("registro rechazado".into());
            }
            let h = self.record_handle(path, name).ok_or("no existe")?;
            self.doc.objects.remove(&h);
            let owner = self.dictionary_at(path);
            if let Some(ObjectType::Dictionary(d)) = self.doc.objects.get_mut(&owner) {
                d.entries.retain(|(entry, _)| entry != name);
            }
            Ok(())
        }
    }

    impl Doc for FakeDoc {
        fn document(&self) -> &Document {
            &self.doc
        }
        fn insunits(&self) -> i16 {
            self.asked.set(self.asked.get() + 1);
            self.doc.header.insertion_units
        }
        fn path(&self) -> Option<std::path::PathBuf> {
            self.path.clone()
        }
        /// Como OCS: una capa con un tipo de línea que el dibujo no tiene lo toma
        /// de su catálogo, y si ahí tampoco está, no se crea.
        fn add_layer(&mut self, config: LayerConfig) {
            let mut layer = Layer::new(&config.name);
            layer.handle = self.doc.allocate_handle();
            if let Some(color) = config.color {
                layer.color = color;
            }
            if let Some(name) = config.linetype {
                if !self.doc.line_types.contains(&name) {
                    if name != "DASHED" {
                        return;
                    }
                    let mut dashed = LineType::new(&name);
                    dashed.handle = self.doc.allocate_handle();
                    dashed.add_element(LineTypeElement::dash(12.7));
                    dashed.add_element(LineTypeElement::space(6.35));
                    dashed.pattern_length = 19.05;
                    self.doc.line_types.add(dashed).unwrap();
                }
                layer.line_type = name;
            }
            self.doc.layers.add(layer).unwrap();
        }
        /// Como el peor anfitrión posible: no registra la aplicación de la
        /// XDATA de las entidades, así que sin `write_record` se pierde al
        /// guardar.
        fn add_entities(&mut self, entities: Vec<EntityType>) -> Vec<Handle> {
            let accepted = self.accept_only.unwrap_or(usize::MAX);
            entities
                .into_iter()
                .enumerate()
                .map(|(i, e)| {
                    if i < accepted {
                        self.doc.add_entity(e).unwrap_or(Handle::NULL)
                    } else {
                        Handle::NULL
                    }
                })
                .collect()
        }
        fn remove_entities(&mut self, handles: Vec<Handle>) -> Vec<bool> {
            self.removals += 1;
            let remove = |h| !self.refuse_removals && self.doc.remove_entity(h).is_some();
            handles.into_iter().map(remove).collect()
        }
        fn write_record(&mut self, handle: Handle, record: ExtendedDataRecord) -> bool {
            let app = record.application_name.clone();
            if !self.doc.app_ids.contains(&app) {
                let mut id = AppId::new(&app);
                id.handle = self.doc.allocate_handle();
                self.doc.app_ids.add(id).unwrap();
            }
            let Some(entity) = self.doc.get_entity_mut(handle) else {
                return false;
            };
            let xd = &mut entity.common_mut().extended_data;
            let kept: Vec<_> = xd
                .records()
                .iter()
                .filter(|r| r.application_name != app)
                .cloned()
                .collect();
            xd.clear();
            for r in kept {
                xd.add_record(r);
            }
            xd.add_record(record);
            true
        }
        fn begin_undo_group(&mut self, label: &str) {
            self.undo_groups.push(label.to_string());
            if self.undoable && self.open_groups == 0 {
                self.before_groups.push(self.doc.clone());
                self.undone.clear();
            }
            self.open_groups += 1;
        }
        fn end_undo_group(&mut self) {
            self.open_groups -= 1;
        }
        fn mark_modified(&mut self) {
            self.modified = true;
        }
        fn push_error(&mut self, msg: &str) {
            self.errors.push(msg.to_string());
        }
        fn selection(&self) -> Vec<Handle> {
            self.selected.clone()
        }
    }
}
