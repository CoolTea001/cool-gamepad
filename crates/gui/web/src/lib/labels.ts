import type { FaceStyle, Source, Target } from '@/types/protocol'

export const BIT = Object.freeze({
  UP: 0x0001,
  DOWN: 0x0002,
  LEFT: 0x0004,
  RIGHT: 0x0008,
  START: 0x0010,
  BACK: 0x0020,
  L3: 0x0040,
  R3: 0x0080,
  LB: 0x0100,
  RB: 0x0200,
  A: 0x1000,
  B: 0x2000,
  X: 0x4000,
  Y: 0x8000,
})

export const FACE_BITS: Record<'north' | 'east' | 'south' | 'west', number> = {
  north: BIT.Y,
  east: BIT.B,
  south: BIT.A,
  west: BIT.X,
}

// Same order as core::input::BUTTONS so labels match what the daemon emits.
export const BUTTON_SEQUENCE = [
  BIT.UP,
  BIT.DOWN,
  BIT.LEFT,
  BIT.RIGHT,
  BIT.START,
  BIT.BACK,
  BIT.L3,
  BIT.R3,
  BIT.LB,
  BIT.RB,
  BIT.A,
  BIT.B,
  BIT.X,
  BIT.Y,
]

export const CHIP_ORDER = [
  BIT.A,
  BIT.B,
  BIT.X,
  BIT.Y,
  BIT.LB,
  BIT.RB,
  BIT.L3,
  BIT.R3,
  BIT.UP,
  BIT.DOWN,
  BIT.LEFT,
  BIT.RIGHT,
  BIT.START,
  BIT.BACK,
]

export const FACE_LABELS: Record<FaceStyle, Record<number, string>> = {
  xbox: { [BIT.A]: 'A', [BIT.B]: 'B', [BIT.X]: 'X', [BIT.Y]: 'Y' },
  nintendo: { [BIT.A]: 'B', [BIT.B]: 'A', [BIT.X]: 'Y', [BIT.Y]: 'X' },
  playstation: { [BIT.A]: '×', [BIT.B]: '○', [BIT.X]: '□', [BIT.Y]: '△' },
}

export const STYLE_NAMES: Record<FaceStyle, string> = {
  xbox: 'Xbox',
  nintendo: 'Nintendo',
  playstation: 'PlayStation',
}

export const PLATFORM_NAMES: Record<string, string> = {
  windows: 'Windows',
  macos: 'macOS',
  linux: 'Linux',
}

export interface Preset {
  id: string
  icon: string
  title: string
  subtitle: string
  source: Source
  target: Target
}

export const PRESETS: Preset[] = [
  {
    id: 'right-stick-mouse',
    icon: 'i-lucide-move',
    title: '右摇杆 → 鼠标',
    subtitle: '推动右摇杆移动指针',
    source: { type: 'right_stick' },
    target: { type: 'mouse_move' },
  },
  {
    id: 'lt-wheel-down',
    icon: 'i-lucide-arrow-down',
    title: 'LT → 滚轮向下',
    subtitle: '按住 LT 向下滚动',
    source: { type: 'lt' },
    target: { type: 'wheel_down' },
  },
  {
    id: 'rt-wheel-up',
    icon: 'i-lucide-arrow-up',
    title: 'RT → 滚轮向上',
    subtitle: '按住 RT 向上滚动',
    source: { type: 'rt' },
    target: { type: 'wheel_up' },
  },
]

export interface QuickTarget {
  label: string
  target: Target
  needsRightStick?: boolean
}

export const QUICK_TARGETS: QuickTarget[] = [
  { label: '鼠标移动', target: { type: 'mouse_move' }, needsRightStick: true },
  { label: '滚轮向上', target: { type: 'wheel_up' } },
  { label: '滚轮向下', target: { type: 'wheel_down' } },
  { label: '鼠标左键', target: { type: 'mouse', button: 'left' } },
  { label: '鼠标右键', target: { type: 'mouse', button: 'right' } },
  { label: '鼠标中键', target: { type: 'mouse', button: 'middle' } },
  { label: '空格', target: { type: 'keys', keys: ['Space'] } },
  { label: '回车', target: { type: 'keys', keys: ['Enter'] } },
  { label: 'Esc', target: { type: 'keys', keys: ['Escape'] } },
  { label: 'Tab', target: { type: 'keys', keys: ['Tab'] } },
  { label: '退格', target: { type: 'keys', keys: ['Backspace'] } },
]

// The daemon reports labels in neutral English. Translate the fixed source and
// target vocabulary in one place so every surface (list, wizard, gesture) matches.
const SOURCE_LABELS: [string, string][] = [
  ['Right Stick', '右摇杆'],
  ['D-Pad Up', '十字键↑'],
  ['D-Pad Down', '十字键↓'],
  ['D-Pad Left', '十字键←'],
  ['D-Pad Right', '十字键→'],
  ['Start', '开始'],
  ['Back', '返回'],
  ['None', '无'],
]

const TARGET_LABELS: [string, string][] = [
  ['Mouse Move', '鼠标移动'],
  ['Wheel Up', '滚轮向上'],
  ['Wheel Down', '滚轮向下'],
  ['Left Click', '鼠标左键'],
  ['Right Click', '鼠标右键'],
  ['Middle Click', '鼠标中键'],
  ['None', '无'],
]

function replaceLabels(value: string | null | undefined, table: [string, string][]): string {
  let text = String(value ?? '')
  for (const [from, to] of table) text = text.replaceAll(from, to)
  return text
}

export function sourceText(value: string | null | undefined): string {
  return replaceLabels(value, SOURCE_LABELS)
}

export function targetText(value: string | null | undefined): string {
  return replaceLabels(value, TARGET_LABELS)
}

export function styleName(style: FaceStyle | string): string {
  return STYLE_NAMES[style as FaceStyle] || '通用'
}

export function platformName(platform: string): string {
  return PLATFORM_NAMES[platform] || platform || '未知'
}

export function faceLabel(style: FaceStyle, bit: number): string {
  return FACE_LABELS[style]?.[bit] || FACE_LABELS.xbox[bit] || ''
}

export function buttonDisplayName(bit: number, style: FaceStyle): string {
  switch (bit) {
    case BIT.UP: return '十字键↑'
    case BIT.DOWN: return '十字键↓'
    case BIT.LEFT: return '十字键←'
    case BIT.RIGHT: return '十字键→'
    case BIT.START: return '开始'
    case BIT.BACK: return '返回'
    case BIT.L3: return 'L3'
    case BIT.R3: return 'R3'
    case BIT.LB: return 'LB'
    case BIT.RB: return 'RB'
    case BIT.A:
    case BIT.B:
    case BIT.X:
    case BIT.Y:
      return faceLabel(style, bit)
    default:
      return '按键'
  }
}

export function buttonsLabel(mask: number, style: FaceStyle): string {
  const parts: string[] = []
  for (const bit of BUTTON_SEQUENCE) {
    if ((mask & bit) === 0) continue
    const label = buttonDisplayName(bit, style)
    if (label && !parts.includes(label)) parts.push(label)
  }
  if (parts.length) return parts.join(' + ')
  if (!mask) return '无'
  return `按键组合 ${mask.toString(16).toUpperCase().padStart(4, '0')}`
}

export function keyLabel(code: string, keyMap?: Map<string, string>): string {
  if (keyMap?.has(code)) return keyMap.get(code)!
  if (!code) return '?'
  if (/^Key[A-Z]$/.test(code)) return code.slice(3)
  if (/^Digit[0-9]$/.test(code)) return code.slice(5)
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) return code
  if (code.startsWith('Numpad')) return `Num ${code.slice(6)}`
  if (code.startsWith('Arrow')) return code.slice(5)
  return code
}

export function formatTime(ms: number): string {
  const date = new Date(ms)
  const pad = (value: number, width = 2) => String(value).padStart(width, '0')
  return `${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}.${pad(date.getMilliseconds(), 3)}`
}

function canonical(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(canonical).join(',')}]`
  if (value && typeof value === 'object') {
    const record = value as Record<string, unknown>
    return `{${Object.keys(record)
      .sort()
      .map((key) => `${JSON.stringify(key)}:${canonical(record[key])}`)
      .join(',')}}`
  }
  return JSON.stringify(value)
}

export function sameSource(a: Source, b: Source): boolean {
  return canonical(a) === canonical(b)
}

export function sameTarget(a: Target, b: Target): boolean {
  return canonical(a) === canonical(b)
}

export function errorText(error: unknown): string {
  if (!error) return '发生未知错误'
  if (typeof error === 'string') return error
  if (error instanceof Error) return error.message || String(error)
  return String(error)
}

export function offlineDetail(error: unknown): string {
  const text = errorText(error)
  // Protocol/platform errors carry information the user can act on. A missing
  // named pipe just means the daemon is not running; replace the raw OS message.
  if (/protocol|not supported|access.*denied|拒绝访问|权限/i.test(text)) {
    return text
  }
  return '后台 daemon 未运行。请在下方启动，或启动后重试。'
}
