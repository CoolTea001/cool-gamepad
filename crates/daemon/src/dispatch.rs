//! Request dispatch. Every daemon command is handled under the state mutex.

use cool_gamepad_core::protocol::{Request, Response};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use crate::state::SharedState;

pub fn dispatch(request: Request, shared: &SharedState, stop: &AtomicBool) -> Response {
    let now = Instant::now();
    let mut guard = match shared.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    let state = &mut *guard;

    match request {
        Request::Snapshot => Response::state(state.snapshot(now)),
        Request::SetEnabled { enabled } => {
            state.set_enabled(enabled);
            Response::state(state.snapshot(now))
        }
        Request::SetBinding { source, target } => match state.set_binding(source, target) {
            Ok(()) => Response::state(state.snapshot(now)),
            Err(message) => Response::error(message),
        },
        Request::RemoveBinding { source } => {
            state.remove_binding(source);
            Response::state(state.snapshot(now))
        }
        Request::ClearBindings => {
            state.clear_bindings();
            Response::state(state.snapshot(now))
        }
        Request::SetToggleCombo { combo } => {
            state.set_toggle_combo(combo);
            Response::state(state.snapshot(now))
        }
        Request::StartCapture { kind } => match state.start_capture(kind, now) {
            Ok(()) => Response::state(state.snapshot(now)),
            Err(message) => Response::error(message),
        },
        Request::CancelCapture => {
            state.cancel_capture();
            Response::state(state.snapshot(now))
        }
        Request::FinishBinding { source, target } => {
            match state.finish_binding(source, target, now) {
                Ok(()) => Response::state(state.snapshot(now)),
                Err(message) => Response::error(message),
            }
        }
        Request::FinishToggle { combo } => match state.finish_toggle(combo, now) {
            Ok(()) => Response::state(state.snapshot(now)),
            Err(message) => Response::error(message),
        },
        Request::SetAutostart { enabled } => match state.set_autostart(enabled) {
            Ok(()) => Response::state(state.snapshot(now)),
            Err(message) => Response::error(message),
        },
        Request::Shutdown => {
            stop.store(true, Ordering::SeqCst);
            Response::state(state.snapshot(now))
        }
    }
}
