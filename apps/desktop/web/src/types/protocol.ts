// TypeScript mirror of the serialized types in `crates/core/src/mapping.rs`
// and `apps/desktop/src-tauri/src/state.rs`. Keeping these beside the Rust
// definitions they mirror is the only contract between the two halves of the
// app, so a change on either side has to be mirrored here.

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

/** Virtual controller families the test page can present. */
export type SimKind = 'xbox' | 'switch' | 'playstation'

export type SimTrigger = 'lt' | 'rt'

export type SimStick = 'left' | 'right'

export interface SimOutput {
  at_ms: number
  label: string
}

/** What the test page sees of the virtual controller. */
export interface SimView {
  active: boolean
  kind: SimKind
  buttons: number
  lt: number
  rt: number
  lx: number
  ly: number
  rx: number
  ry: number
  outputs: SimOutput[]
  hit: number[]
}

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
  version: string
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
  sim: SimView
  inject_blocked: boolean
  inject_error: string | null
  inject_available: boolean
  save_failed: boolean
  autostart: boolean
  config_path: string
  log: LogRow[]
  flash: boolean | null
}

/** The envelope every mutating Rust command returns. */
export type Reply =
  | { status: 'state'; snapshot: Snapshot }
  | { status: 'error'; message: string }
