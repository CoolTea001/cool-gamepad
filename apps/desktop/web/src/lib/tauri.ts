import { invoke } from '@tauri-apps/api/core'
import type {
  CaptureKind,
  KeyOption,
  Reply,
  SimKind,
  SimStick,
  SimTrigger,
  Snapshot,
  Source,
  Target,
} from '@/types/protocol'

/** True while the page is hosted by the Tauri WebView (not `vite` in a tab). */
export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

/**
 * Unwraps the `{ status, snapshot | message }` envelope the Rust commands
 * return, so callers only ever deal with a snapshot or a thrown error.
 */
function unwrap(reply: Reply): Snapshot {
  if (reply && reply.status === 'state') return reply.snapshot
  const message = reply?.status === 'error' ? reply.message : 'The app returned an unexpected reply.'
  throw new Error(message)
}

export function fetchSnapshot(): Promise<Snapshot> {
  return invoke<Snapshot>('snapshot')
}

export function keyCatalog(): Promise<KeyOption[]> {
  return invoke<KeyOption[]>('key_catalog')
}

export function setEnabled(enabled: boolean): Promise<Snapshot> {
  return invoke<Reply>('set_enabled', { enabled }).then(unwrap)
}

export function setBinding(source: Source, target: Target): Promise<Snapshot> {
  return invoke<Reply>('set_binding', { source, target }).then(unwrap)
}

export function removeBinding(source: Source): Promise<Snapshot> {
  return invoke<Reply>('remove_binding', { source }).then(unwrap)
}

export function clearBindings(): Promise<Snapshot> {
  return invoke<Reply>('clear_bindings').then(unwrap)
}

export function setToggleCombo(combo: number | null): Promise<Snapshot> {
  return invoke<Reply>('set_toggle_combo', { combo }).then(unwrap)
}

export function startCapture(kind: CaptureKind): Promise<Snapshot> {
  return invoke<Reply>('start_capture', { kind }).then(unwrap)
}

export function cancelCapture(): Promise<Snapshot> {
  return invoke<Reply>('cancel_capture').then(unwrap)
}

export function finishBinding(source: Source, target: Target): Promise<Snapshot> {
  return invoke<Reply>('finish_binding', { source, target }).then(unwrap)
}

export function finishToggle(combo: number): Promise<Snapshot> {
  return invoke<Reply>('finish_toggle', { combo }).then(unwrap)
}

export function setAutostart(enabled: boolean): Promise<Snapshot> {
  return invoke<Reply>('set_autostart', { enabled }).then(unwrap)
}

// ------------------------------------------------------------- simulation
//
// These drive the virtual controller the test page presents. The Rust side
// feeds the same engine hardware does, so the app reacts exactly as it would
// to a real pad; the outputs are recorded for the page instead of injected.

export function simConnect(kind: SimKind): Promise<Snapshot> {
  return invoke<Reply>('sim_connect', { kind }).then(unwrap)
}

export function simDisconnect(): Promise<Snapshot> {
  return invoke<Reply>('sim_disconnect').then(unwrap)
}

export function simButton(bit: number, down: boolean): Promise<Snapshot> {
  return invoke<Reply>('sim_button', { bit, down }).then(unwrap)
}

export function simButtons(mask: number): Promise<Snapshot> {
  return invoke<Reply>('sim_buttons', { mask }).then(unwrap)
}

export function simTrigger(trigger: SimTrigger, value: number): Promise<Snapshot> {
  return invoke<Reply>('sim_trigger', { trigger, value }).then(unwrap)
}

export function simStick(stick: SimStick, x: number, y: number): Promise<Snapshot> {
  return invoke<Reply>('sim_stick', { stick, x, y }).then(unwrap)
}

export function simReleaseAll(): Promise<Snapshot> {
  return invoke<Reply>('sim_release_all').then(unwrap)
}

/** Destroys this window. Mapping keeps running in the tray. */
export function closeWindow(): Promise<void> {
  return invoke('close_window')
}

export function quitApp(): Promise<void> {
  return invoke('quit')
}
