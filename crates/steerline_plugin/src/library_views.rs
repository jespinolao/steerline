//! Las vistas laterales de la biblioteca, que se preparan en segundo plano la
//! primera vez que se abre su cuadro.
//!
//! Son cientos, y prepararlas ocupa hasta cuatro núcleos durante varios
//! segundos: quien abre OCS para otra cosa no lo paga. El cuadro no espera: la
//! vista que aún no está se genera al pedirla.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{Builder, JoinHandle};

pub(crate) struct LibraryViews {
    state: Mutex<State>,
    /// Con `true`, la preparación deja las que falten.
    stop: Arc<AtomicBool>,
}

enum State {
    /// Nadie las prepara: cada una se genera al pedirla, como en las pruebas.
    OnDemand,
    /// Esperan a que se abra la biblioteca.
    Waiting,
    /// En marcha, o ya listas.
    Started(JoinHandle<()>),
}

impl LibraryViews {
    pub(crate) fn on_demand() -> LibraryViews {
        LibraryViews::from(State::OnDemand)
    }

    pub(crate) fn waiting() -> LibraryViews {
        LibraryViews::from(State::Waiting)
    }

    fn from(state: State) -> LibraryViews {
        LibraryViews {
            state: Mutex::new(state),
            stop: Arc::default(),
        }
    }

    /// Se abre la biblioteca: `prepare` corre en segundo plano, una sola vez,
    /// con la señal que la corta.
    pub(crate) fn start(&self, prepare: impl FnOnce(&AtomicBool) + Send + 'static) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        if !matches!(*state, State::Waiting) {
            return;
        }
        let stop = Arc::clone(&self.stop);
        let thread = Builder::new()
            .name("steerline-vistas".into())
            .spawn(move || prepare(&stop));
        // Sin hilo, cada vista se genera al pedirla.
        *state = thread.map_or(State::OnDemand, State::Started);
    }

    #[cfg(test)]
    pub(crate) fn started(&self) -> bool {
        matches!(*self.state.lock().unwrap(), State::Started(_))
    }
}

impl Drop for LibraryViews {
    /// Antes de soltar el complemento, la preparación termina la vista en que
    /// va y no empieza otra.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let Ok(state) = self.state.get_mut() else {
            return;
        };
        if let State::Started(thread) = std::mem::replace(state, State::OnDemand) {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    #[test]
    fn the_views_are_prepared_once_and_only_when_the_library_opens() {
        let (sender, receiver) = channel();
        let views = LibraryViews::waiting();
        assert!(!views.started());
        for _ in 0..3 {
            let sender = sender.clone();
            views.start(move |_| sender.send(()).unwrap());
        }
        assert!(views.started());
        drop((views, sender));
        assert_eq!(receiver.iter().count(), 1);
    }

    #[test]
    fn nobody_prepares_the_views_of_a_plugin_that_ocs_did_not_load() {
        let views = LibraryViews::on_demand();
        views.start(|_| panic!("las prepara"));
        assert!(!views.started());
    }

    /// Al soltar el complemento, la preparación se corta: sin la señal, esta
    /// prueba no terminaría.
    #[test]
    fn letting_go_of_the_plugin_stops_the_preparation() {
        let views = LibraryViews::waiting();
        views.start(|stop| {
            while !stop.load(Ordering::Relaxed) {
                std::thread::yield_now();
            }
        });
        drop(views);
    }
}
