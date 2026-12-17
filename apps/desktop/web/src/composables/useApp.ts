import { computed, reactive } from 'vue'
import * as bridge from '@/lib/tauri'
import { errorText, offlineDetail } from '@/lib/labels'
import type { KeyOption, Snapshot } from '@/types/protocol'

interface AppStore {
  snapshot: Snapshot | null
  offline: boolean
  offlineMessage: string
  failCount: number
  polling: boolean
  pollAgain: boolean
  pollTimer: number | null
  keys: KeyOption[]
  keyMap: Map<string, string>
  catalogLoaded: boolean
}

const state = reactive<AppStore>({
  snapshot: null,
  offline: false,
  offlineMessage: '',
  failCount: 0,
  polling: false,
  pollAgain: false,
  pollTimer: null,
  keys: [],
  keyMap: new Map(),
  catalogLoaded: false,
})

const fastPollSources = reactive(new Set<string>())
let started = false

/**
 * The window is a view over state that lives in the Rust process, so it has to
 * refresh while it is open. Two cadences are enough: the input page asks for
 * the fast one while it is showing live controller state, everything else is
 * slow.
 *
 * Nothing here runs after the window is destroyed, which is the point: the
 * mapping loop is on the Rust side and does not depend on this timer.
 */
function pollDelay(): number {
  if (state.offline) return 1200
  return fastPollSources.size > 0 ? 55 : 120
}

function clearPollTimer() {
  if (state.pollTimer !== null) {
    window.clearTimeout(state.pollTimer)
    state.pollTimer = null
  }
}

function schedulePoll(delay: number) {
  if (state.polling) {
    state.pollAgain = true
    return
  }
  clearPollTimer()
  state.pollTimer = window.setTimeout(() => {
    state.pollTimer = null
    void pollOnce()
  }, Math.max(0, delay))
}

function kickPoll() {
  if (state.polling) {
    state.pollAgain = true
    return
  }
  clearPollTimer()
  void pollOnce()
}

function applySnapshot(snapshot: Snapshot) {
  state.snapshot = snapshot
  state.failCount = 0
  state.offline = false
  state.offlineMessage = ''
}

async function pollOnce() {
  if (state.polling) {
    state.pollAgain = true
    return
  }
  if (!bridge.isTauriRuntime()) return

  state.polling = true
  let failure: unknown = null
  try {
    applySnapshot(await bridge.fetchSnapshot())
  } catch (error) {
    state.failCount += 1
    failure = error
  }
  state.polling = false

  if (failure) {
    // A single missed poll is noise (the app may be mid-mutation); three in a
    // row means the window really lost its backend.
    if (state.snapshot || state.failCount >= 3) {
      state.offline = true
      state.offlineMessage = offlineDetail(failure)
    }
  }

  if (state.pollAgain) {
    state.pollAgain = false
    schedulePoll(0)
  } else {
    schedulePoll(pollDelay())
  }
}

/**
 * Runs a mutating command. The reply already carries the new snapshot, so the
 * UI updates without waiting for the next poll.
 */
async function command(run: () => Promise<Snapshot>): Promise<Snapshot> {
  try {
    const snapshot = await run()
    applySnapshot(snapshot)
    return snapshot
  } catch (error) {
    schedulePoll(0)
    throw error
  }
}

async function loadCatalog() {
  try {
    const items = await bridge.keyCatalog()
    state.keys = Array.isArray(items) ? items : []
    state.keyMap = new Map(state.keys.map((item) => [item.code, item.label]))
    state.catalogLoaded = true
  } catch (error) {
    state.catalogLoaded = false
    state.keys = []
    state.keyMap = new Map()
    console.error('Could not load the key catalog', error)
  }
}

async function initApp() {
  if (started) return
  started = true

  if (!bridge.isTauriRuntime()) {
    state.offline = true
    state.offlineMessage = '此界面需要在 Cool Gamepad 桌面应用中打开。'
    return
  }

  await loadCatalog()
  void pollOnce()
}

/** Add/remove a caller that needs the fast (55 ms) cadence. */
function setFastPoll(source: string, active: boolean) {
  if (active) fastPollSources.add(source)
  else fastPollSources.delete(source)
}

const status = computed<'connecting' | 'online' | 'offline'>(() => {
  if (state.offline) return 'offline'
  return state.snapshot ? 'online' : 'connecting'
})

export function useApp() {
  return {
    state,
    status,
    initApp,
    command,
    kickPoll,
    setFastPoll,
    errorText,
  }
}

// Keep a single poll loop when Vite hot-reloads this module in development.
if (import.meta.hot) {
  import.meta.hot.dispose(() => {
    clearPollTimer()
    started = false
  })
}
