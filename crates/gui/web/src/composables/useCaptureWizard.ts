import { reactive } from 'vue'
import { useToast } from '@nuxt/ui/composables'
import { buttonsLabel, errorText, sourceText } from '@/lib/labels'
import type { CaptureKind, Snapshot, Source, Target } from '@/types/protocol'
import { useDaemon } from './useDaemon'

export interface WizardState {
  open: boolean
  kind: CaptureKind
  step: 'source' | 'target'
  source: Source | null
  sourceLabel: string
  held: string[]
  keys: string[]
  finishing: boolean
}

const wizard = reactive<WizardState>({
  open: false,
  kind: 'binding',
  step: 'source',
  source: null,
  sourceLabel: '',
  held: [],
  keys: [],
  finishing: false,
})

export function useCaptureWizard() {
  const toast = useToast()
  const { state: daemon, command, setFastPoll } = useDaemon()

  function fail(error: unknown) {
    toast.add({
      title: errorText(error),
      color: 'error',
      icon: 'i-lucide-triangle-alert',
    })
  }

  function closeWizard() {
    wizard.open = false
    setFastPoll('wizard', false)
  }

  async function startWizard(kind: CaptureKind) {
    if (!daemon.snapshot) {
      toast.add({ title: 'daemon 当前离线。', color: 'error', icon: 'i-lucide-triangle-alert' })
      return
    }
    if (wizard.open) return

    try {
      const snapshot = await command({ op: 'start_capture', kind })
      if (!snapshot.capture?.active) {
        throw new Error('daemon 没有进入捕获模式。')
      }
      wizard.kind = kind
      wizard.step = 'source'
      wizard.source = null
      wizard.sourceLabel = ''
      wizard.held = []
      wizard.keys = []
      wizard.finishing = false
      wizard.open = true
      setFastPoll('wizard', true)
    } catch (error) {
      fail(error)
    }
  }

  async function cancelWizard() {
    if (!wizard.open || wizard.finishing) return
    closeWizard()
    try {
      await command({ op: 'cancel_capture' })
    } catch (error) {
      fail(error)
    }
  }

  function chooseAnalog(sourceType: 'right_stick' | 'lt' | 'rt') {
    if (!wizard.open || wizard.kind !== 'binding' || wizard.step !== 'source' || wizard.finishing) {
      return
    }
    const sources: Record<string, Source> = {
      right_stick: { type: 'right_stick' },
      lt: { type: 'lt' },
      rt: { type: 'rt' },
    }
    const labels: Record<string, string> = {
      right_stick: '右摇杆',
      lt: 'LT',
      rt: 'RT',
    }
    const source = sources[sourceType]
    if (!source) return
    wizard.source = source
    wizard.sourceLabel = labels[sourceType]!
    wizard.step = 'target'
    wizard.held = []
    wizard.keys = []
  }

  async function finishBinding(target: Target) {
    if (!wizard.open || wizard.kind !== 'binding' || wizard.finishing) return
    if (!wizard.source) return
    if (target.type === 'keys' && (!Array.isArray(target.keys) || !target.keys.length)) {
      toast.add({ title: '请至少选择一个按键。', color: 'error', icon: 'i-lucide-triangle-alert' })
      return
    }

    wizard.finishing = true
    try {
      await command({ op: 'finish_binding', source: wizard.source, target })
      wizard.finishing = false
      closeWizard()
      toast.add({ title: '映射已保存', color: 'primary', icon: 'i-lucide-check' })
    } catch (error) {
      wizard.finishing = false
      fail(error)
    }
  }

  async function finishToggle(combo: number) {
    if (!wizard.open || wizard.kind !== 'toggle' || wizard.finishing) return
    if (!combo) return

    wizard.finishing = true
    try {
      await command({ op: 'finish_toggle', combo })
      wizard.finishing = false
      closeWizard()
      toast.add({ title: '切换手势已保存', color: 'primary', icon: 'i-lucide-check' })
    } catch (error) {
      wizard.finishing = false
      fail(error)
    }
  }

  /**
   * Translate a daemon capture update into wizard navigation. Called from the
   * CaptureWizard component's snapshot watcher while the modal is open.
   */
  function handleSnapshot(snapshot: Snapshot) {
    if (!wizard.open || wizard.finishing) return

    if (
      wizard.kind === 'binding' &&
      wizard.step === 'source' &&
      snapshot.capture.active &&
      snapshot.capture.captured_buttons !== null &&
      snapshot.capture.captured_buttons !== undefined
    ) {
      const mask = snapshot.capture.captured_buttons
      wizard.source = { type: 'buttons', mask }
      wizard.sourceLabel = sourceText(snapshot.capture.captured_label) || buttonsLabel(mask, snapshot.style)
      wizard.step = 'target'
      wizard.held = []
      wizard.keys = []
      return
    }

    if (
      wizard.kind === 'toggle' &&
      snapshot.capture.active &&
      snapshot.capture.captured_buttons !== null &&
      snapshot.capture.captured_buttons !== undefined
    ) {
      void finishToggle(snapshot.capture.captured_buttons)
    }
  }

  return {
    wizard,
    startWizard,
    cancelWizard,
    chooseAnalog,
    finishBinding,
    finishToggle,
    handleSnapshot,
  }
}
