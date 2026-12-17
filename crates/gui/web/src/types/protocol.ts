// TypeScript mirror of `crates/core/src/protocol.rs` and the serialized
// mapping types from `crates/core/src/mapping.rs`.

export const PROTOCOL_VERSION = 2

export interface KeyOption {
  code: string
  label: string
}

export type FaceStyle = 'xbox' | 'nintendo' | 'playstation'

export interface Pad {
  connected: boolean
  buttons: number
  lt: number
  rt: number
  lx: number
  ly: number
  rx: number
  ry: number
}

export type Source =
  | { type: 'buttons'; mask: number }
  | { type: 'right_stick' }
  | { type: 'lt' }
  | { type: 'rt' }

export type MouseButton = 'left' | 'right' | 'middle'

export type Target =
  | { type: 'keys'; keys: string[] }
  | { type: 'mouse_move' }
  | { type: 'wheel_up' }
  | { type: 'wheel_down' }
  | { type: 'mouse'; button: MouseButton }

export type CaptureKind = 'binding' | 'toggle'

export interface BindingView {
  index: number
  source: Source
  source_label: string
  target: Target
  target_label: string
  active: boolean
}

export interface CaptureView {
  active: boolean
  kind: CaptureKind | null
  captured_buttons: number | null
  captured_label: string | null
}

export interface LogRow {
  at_ms: number
  label: string
  detail: string
}

export interface Snapshot {
  protocol: number
  daemon_version: string
  platform: string
  pad: Pad
  device: string | null
  style: FaceStyle
  poll_hz: number
  error: string | null
  enabled: boolean
  toggle_combo: number | null
  toggle_combo_label: string | null
  bindings: BindingView[]
  capture: CaptureView
  inject_blocked: boolean
  save_failed: boolean
  autostart: boolean
  config_path: string
  log: LogRow[]
  flash: boolean | null
}

export type Request =
  | { op: 'snapshot' }
  | { op: 'set_enabled'; enabled: boolean }
  | { op: 'set_binding'; source: Source; target: Target }
  | { op: 'remove_binding'; source: Source }
  | { op: 'clear_bindings' }
  | { op: 'set_toggle_combo'; combo: number | null }
  | { op: 'start_capture'; kind: CaptureKind }
  | { op: 'cancel_capture' }
  | { op: 'finish_binding'; source: Source; target: Target }
  | { op: 'finish_toggle'; combo: number }
  | { op: 'set_autostart'; enabled: boolean }
  | { op: 'shutdown' }

export type Response =
  | { status: 'state'; snapshot: Snapshot }
  | { status: 'error'; message: string }
