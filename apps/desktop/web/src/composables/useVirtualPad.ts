import { computed, onBeforeUnmount, ref } from 'vue'
import { useToast } from '@nuxt/ui/composables'
import * as bridge from '@/lib/tauri'
import { errorText } from '@/lib/labels'
import type { SimKind, SimStick, SimTrigger } from '@/types/protocol'
import { useApp } from './useApp'

/**
 * Connection and pointer plumbing for the virtual controller.
 *
 * Every call here is a real state change in the Rust process: the same engine
 * hardware feeds runs, the same capture wizard receives the chord, and the
 * mapping list lights up. The only difference is that the outputs are recorded
 * instead of injected, so testing a mapping cannot press keys in whatever
 * window happens to have focus.
 *
 * Keyboard shortcuts are *not* here — see `useSimShortcuts`, which lives at app
 * level so the pad keeps responding outside the test page.
 */
export function useVirtualPad() {
  const { state, command, setFastPoll } = useApp()
  const toast = useToast()

  const busy = ref(false)
  /** Last pointer values, so a stick drag only sends on real movement. */
  const lastStick = { left: { x: 0, y: 0 }, right: { x: 0, y: 0 } }
  /** Coalesce analog traffic: a drag produces more events than the backend needs. */
  const pending = new Map<string, { run: () => Promise<unknown>; timer: number }>()

  const sim = computed(() => state.snapshot?.sim ?? null)
  const active = computed(() => Boolean(sim.value?.active))
  const kind = computed<SimKind>(() => sim.value?.kind ?? 'xbox')

  function fail(error: unknown) {
    toast.add({
      title: errorText(error),
      description: '模拟手柄没有生效。',
      color: 'error',
      icon: 'i-lucide-triangle-alert',
    })
  }

  async function quietly(run: () => Promise<unknown>) {
    try {
      await command(run as () => Promise<never>)
    } catch (error) {
      fail(error)
    }
  }

  /**
   * Analog input arrives faster than the round trip can carry it. Coalescing on
   * a short timer keeps the latest value per channel and drops the rest, which
   * is what the engine would do anyway on its next tick.
   */
  function throttled(key: string, run: () => Promise<unknown>, delay = 16) {
    const existing = pending.get(key)
    if (existing) {
      existing.run = run
      return
    }
    const entry = {
      run,
      timer: window.setTimeout(() => {
        pending.delete(key)
        void quietly(entry.run)
      }, delay),
    }
    pending.set(key, entry)
  }

  async function connect(next: SimKind) {
    if (busy.value) return
    busy.value = true
    setFastPoll('test', true)
    try {
      await command(() => bridge.simConnect(next))
      toast.add({
        title: '模拟手柄已连接',
        description: '现在点击手柄上的按键，Cool Gamepad 会像收到真实输入一样响应。',
        color: 'primary',
        icon: 'i-lucide-plug',
      })
    } catch (error) {
      fail(error)
    } finally {
      busy.value = false
    }
  }

  async function disconnect() {
    if (busy.value) return
    busy.value = true
    try {
      await command(() => bridge.simDisconnect())
      setFastPoll('test', false)
    } catch (error) {
      fail(error)
    } finally {
      busy.value = false
    }
  }

  function button(bit: number, down: boolean) {
    if (!active.value) return
    void quietly(() => bridge.simButton(bit, down))
  }

  function trigger(which: SimTrigger, value: number) {
    if (!active.value) return
    throttled(`trigger:${which}`, () => bridge.simTrigger(which, value))
  }

  function stick(which: SimStick, x: number, y: number) {
    if (!active.value) return
    const last = lastStick[which]
    if (last.x === x && last.y === y) return
    last.x = x
    last.y = y
    throttled(`stick:${which}`, () => bridge.simStick(which, x, y))
  }

  onBeforeUnmount(() => {
    for (const entry of pending.values()) window.clearTimeout(entry.timer)
    pending.clear()
    setFastPoll('test', false)
  })

  return {
    busy,
    active,
    kind,
    sim,
    connect,
    disconnect,
    button,
    trigger,
    stick,
  }
}
