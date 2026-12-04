use crate::{Kind, Outcome, Record, Scope, native, scope};
use std::{marker::PhantomData, rc::Rc};

pub struct Guard {
    active: Option<Active>,
    local: PhantomData<Rc<()>>,
    marker: Option<u64>,
}
struct Active {
    scope: Scope,
    record: Record,
    cpu: Option<u64>,
}
impl Guard {
    pub(crate) fn empty() -> Self {
        Self {
            active: None,
            marker: None,
            local: PhantomData,
        }
    }
    pub(crate) fn blocked() -> Self {
        let id = crate::session::identity();
        scope::push(id, None);
        Self {
            marker: Some(id),
            active: None,
            local: PhantomData,
        }
    }
    pub(crate) fn new(scope: Scope, name: String, kind: Kind) -> Self {
        let id = crate::session::identity();
        let options = scope.session.0.options;
        let emitted = options.native && native::begin(id, scope.session.0.id, scope.parent, &name);
        let record = Record {
            id,
            parent: scope.parent,
            enclosing: crate::current()
                .filter(|outer| outer.session.0.id == scope.session.0.id)
                .and_then(|outer| outer.parent),
            name,
            kind,
            thread: scope::thread(),
            native: native::thread(),
            start: scope.session.0.elapsed(),
            end: 0,
            cpu: None,
            outcome: Outcome::Abandoned,
            emitted,
        };
        let cpu = options.cpu.then(native::cpu).flatten();
        scope::push(
            id,
            Some(Scope {
                session: scope.session.clone(),
                parent: Some(id),
            }),
        );
        Self {
            marker: Some(id),
            active: Some(Active { scope, record, cpu }),
            local: PhantomData,
        }
    }
    pub fn finish(&mut self, success: bool) {
        self.close(if success {
            Outcome::Success
        } else {
            Outcome::Failure
        });
    }
    fn close(&mut self, outcome: Outcome) {
        if let Some(id) = self.marker.take() {
            scope::remove(id);
        }
        let Some(mut active) = self.active.take() else {
            return;
        };
        active.record.end = active.scope.session.0.elapsed();
        active.record.cpu = active
            .cpu
            .and_then(|start| native::cpu()?.checked_sub(start));
        active.record.outcome = outcome;
        if active.record.emitted {
            native::end(active.record.id, outcome);
        }
        let mut state = active
            .scope
            .session
            .0
            .state
            .lock()
            .expect("observation state");
        state.open -= 1;
        state.records.push(active.record);
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        self.close(if std::thread::panicking() {
            Outcome::Panicked
        } else {
            Outcome::Abandoned
        });
    }
}
