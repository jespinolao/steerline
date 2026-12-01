//! Buzón entre los comandos interactivos y `dispatch`.
//!
//! Un paso de un comando interactivo no tiene el dibujo a mano. Al terminar,
//! el comando deja en el buzón lo que hay que escribir y devuelve la línea
//! `STLN TERMINAR <n>`; OCS la ejecuta al cerrar el comando y
//! `dispatch`, ya con el dibujo, retira el trabajo y lo escribe.
//!
//! Cada comando de Steerline que empieza vacía el buzón y abre una
//! generación nueva `n`; el que solo a veces deja algo (Configuración), recién
//! al dejarlo (`Mailbox::later`). Solo se retira lo que dejó el comando de la
//! generación vigente, con su número y en el mismo dibujo en que empezó: lo
//! que quedó de un comando anterior o de otro dibujo nunca se escribe.
use std::sync::{Arc, Mutex, MutexGuard};

use ocs_plugin_api::host::CommandStep;

use crate::commands;

struct Posted<W> {
    generation: u64,
    tab: u64,
    work: W,
}

struct State<W> {
    generation: u64,
    posted: Option<Posted<W>>,
}

pub struct Mailbox<W> {
    state: Arc<Mutex<State<W>>>,
}

/// Lo que recibe un comando al empezar para dejar su trabajo en el buzón.
pub struct Ticket<W> {
    state: Arc<Mutex<State<W>>>,
    generation: u64,
    tab: u64,
}

/// Lo que recibe un comando que solo a veces deja algo: abre el buzón recién
/// al dejarlo. Mientras tanto, el comando anterior (una conducción guardada)
/// sigue vigente.
pub struct Later<W> {
    state: Arc<Mutex<State<W>>>,
    tab: u64,
}

fn lock<W>(state: &Mutex<State<W>>) -> MutexGuard<'_, State<W>> {
    state.lock().unwrap_or_else(|e| e.into_inner())
}

/// Vacía el buzón y abre una generación nueva en el dibujo `tab`: la del
/// boleto que devuelve.
fn open<W>(state: &Arc<Mutex<State<W>>>, tab: u64) -> Ticket<W> {
    let mut locked = lock(state);
    locked.generation += 1;
    locked.posted = None;
    Ticket {
        state: Arc::clone(state),
        generation: locked.generation,
        tab,
    }
}

impl<W> Default for Mailbox<W> {
    fn default() -> Self {
        Self {
            state: Arc::new(Mutex::new(State {
                generation: 0,
                posted: None,
            })),
        }
    }
}

impl<W> Clone for Ticket<W> {
    fn clone(&self) -> Self {
        Self {
            state: Arc::clone(&self.state),
            generation: self.generation,
            tab: self.tab,
        }
    }
}

/// Por qué `STLN TERMINAR <n>` no escribe nada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// No hay nada pendiente: TERMINAR escrito a mano o ya retirado.
    Nothing,
    /// Otro comando de Steerline empezó antes de que OCS pidiera escribirlo.
    Superseded,
    /// OCS pidió escribirlo con otro dibujo activo.
    OtherDrawing,
}

impl Refusal {
    /// El error para la línea de comandos.
    pub fn message(self) -> String {
        match self {
            Refusal::Nothing => tr!("mailbox", "nothing"),
            Refusal::Superseded => tr!("mailbox", "superseded"),
            Refusal::OtherDrawing => tr!("mailbox", "other-drawing"),
        }
    }
}

impl<W> Mailbox<W> {
    /// Empieza un comando en el dibujo `tab`: vacía el buzón y abre una
    /// generación nueva, la del boleto que devuelve.
    pub fn open(&self, tab: u64) -> Ticket<W> {
        open(&self.state, tab)
    }

    /// Empieza en el dibujo `tab` un comando que abre el buzón solo si deja
    /// algo (`Later::post`).
    pub fn later(&self, tab: u64) -> Later<W> {
        Later {
            state: Arc::clone(&self.state),
            tab,
        }
    }

    /// Retira el trabajo que dejó el comando de la generación `generation`
    /// en el dibujo `tab`, si es el de la generación vigente; si no, dice por
    /// qué no hay nada que escribir. Lo que hubiera en el buzón se descarta en
    /// todo caso.
    pub fn claim(&self, generation: Option<u64>, tab: u64) -> Result<W, Refusal> {
        let mut state = lock(&self.state);
        let current = state.generation;
        let posted = state.posted.take();
        let generation = generation.ok_or(Refusal::Nothing)?;
        if generation != current {
            return Err(Refusal::Superseded);
        }
        let posted = posted.ok_or(Refusal::Nothing)?;
        if posted.generation != current {
            return Err(Refusal::Superseded);
        }
        if posted.tab != tab {
            return Err(Refusal::OtherDrawing);
        }
        Ok(posted.work)
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        lock(&self.state).posted.is_none()
    }
}

impl<W> Ticket<W> {
    #[cfg(test)]
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Si es el boleto del último comando de Steerline que empezó.
    pub fn is_current(&self) -> bool {
        lock(&self.state).generation == self.generation
    }

    /// El dibujo en que empezó su comando.
    pub fn tab(&self) -> u64 {
        self.tab
    }

    /// Deja `work` en el buzón y pide a OCS que lo escriba. Si entretanto
    /// empezó otro comando de Steerline, no deja nada y termina.
    pub fn post(&self, work: W) -> CommandStep {
        let mut state = lock(&self.state);
        if state.generation != self.generation {
            return CommandStep::Cancel;
        }
        state.posted = Some(Posted {
            generation: self.generation,
            tab: self.tab,
            work,
        });
        CommandStep::Dispatch(commands::finish_line(self.generation))
    }
}

impl<W> Later<W> {
    /// Abre el buzón, como un comando que empieza, deja `work` y pide a OCS
    /// que lo escriba.
    pub fn post(&self, work: W) -> CommandStep {
        open(&self.state, self.tab).post(work)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{parse, Command};

    /// La generación que pide escribir la línea de `step`.
    fn dispatched(step: CommandStep) -> Option<u64> {
        match step {
            CommandStep::Dispatch(line) => match parse(&line) {
                Some(Ok(Command::Finish(generation))) => generation,
                other => panic!("«{line}» no es TERMINAR: {other:?}"),
            },
            other => panic!("se esperaba Dispatch: {other:?}"),
        }
    }

    #[test]
    fn the_command_that_posted_claims_its_work() {
        let mailbox = Mailbox::default();
        let ticket = mailbox.open(3);
        let generation = dispatched(ticket.post("trabajo"));
        assert_eq!(generation, Some(ticket.generation()));
        assert_eq!(mailbox.claim(generation, 3), Ok("trabajo"));
        assert!(mailbox.is_empty());
        assert_eq!(
            mailbox.claim(generation, 3),
            Err(Refusal::Nothing),
            "se retira una sola vez"
        );
    }

    #[test]
    fn a_new_command_empties_the_mailbox() {
        let mailbox = Mailbox::default();
        let old = mailbox.open(0);
        let generation = dispatched(old.post("viejo"));
        let _new = mailbox.open(0);
        assert!(mailbox.is_empty());
        assert_eq!(mailbox.claim(generation, 0), Err(Refusal::Superseded));
    }

    /// Un comando que abre el buzón solo al dejar algo no cambia nada
    /// mientras no lo deja: el comando anterior sigue vigente. Al dejarlo,
    /// abre una generación nueva, como un comando que empieza.
    #[test]
    fn a_later_ticket_opens_the_mailbox_only_when_it_posts() {
        let mailbox = Mailbox::default();
        let earlier = mailbox.open(2);
        let later = mailbox.later(2);
        assert!(earlier.is_current());
        let generation = dispatched(later.post("cambio"));
        assert!(!earlier.is_current());
        assert_eq!(generation, Some(earlier.generation() + 1));
        assert_eq!(mailbox.claim(generation, 2), Ok("cambio"));
    }

    #[test]
    fn a_superseded_command_posts_nothing() {
        let mailbox = Mailbox::default();
        let old = mailbox.open(0);
        let _new = mailbox.open(0);
        assert!(matches!(old.post("viejo"), CommandStep::Cancel));
        assert!(mailbox.is_empty());
    }

    #[test]
    fn only_the_dispatched_generation_in_the_same_drawing_claims() {
        let mailbox = Mailbox::default();
        let ticket = mailbox.open(1);
        let generation = dispatched(ticket.post("a"));
        // STLN TERMINAR escrito a mano, sin número: no escribe nada y
        // descarta lo pendiente.
        assert_eq!(mailbox.claim(None, 1), Err(Refusal::Nothing));
        assert!(mailbox.is_empty());

        let ticket = mailbox.open(1);
        let generation_b = dispatched(ticket.post("b"));
        assert_ne!(generation, generation_b);
        assert_eq!(
            mailbox.claim(generation, 1),
            Err(Refusal::Superseded),
            "otra generación"
        );
        assert!(mailbox.is_empty());

        let ticket = mailbox.open(1);
        let generation_c = dispatched(ticket.post("c"));
        assert_eq!(
            mailbox.claim(generation_c, 2),
            Err(Refusal::OtherDrawing),
            "otro dibujo"
        );
        assert!(mailbox.is_empty());
    }

    /// Cada rechazo dice por qué no se dibujó nada, en una sola oración.
    #[test]
    fn every_refusal_says_why_in_one_sentence() {
        let all = [Refusal::Nothing, Refusal::Superseded, Refusal::OtherDrawing];
        let messages: Vec<String> = all.iter().map(|r| r.message()).collect();
        for (i, m) in messages.iter().enumerate() {
            assert!(!m.contains("  "), "{m:?}");
            assert!(m.ends_with('.'), "{m:?}");
            assert!(!messages[..i].contains(m), "repetido: {m:?}");
        }
        assert!(Refusal::OtherDrawing.message().contains("otro dibujo"));
        assert!(Refusal::Superseded.message().contains("otro comando"));
    }
}
