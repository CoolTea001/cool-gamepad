import { computed, reactive } from 'vue'
import { daemonCall, ensureDaemon, isTauriRuntime, keyCatalog } from '@/lib/tauri'
import { errorText, offlineDetail } from '@/lib/labels'
import { PROTOCOL_VERSION } from '@/types/protocol'
import type { KeyOption, Request, Response, Snapshot } from '@/types/protocol'

interface DaemonState {
  snapshot: Snapshot | null
  offline: boolean
  offlineMessage: string
  failCount: number
  polling: boolean
  pollAgain: boolean
  pollTimer: number | null
  mutation: number
  ensureError: string
  keys: KeyOption[]
  keyMap: Map<string, string>
  catalogLoaded: boolean
}

const state = reactive<DaemonState>({
  snapshot: null,
  offline: false,
  offlineMessage: '',
  failCount: 0,
  polling: false,
  pollAgain: false,
  pollTimer: null,
  mutation: 0,
  ensureError: '',
  keys: [],
  keyMap: new Map(),
  catalogLoaded: false,
})

const fastPollSources = reactive(new Set<string>())
let started = false

function invokeState(request: Request): Promise<Snapshot> {
  return daemonCall(request).then((response: Response) => {
    if (!response || response.status !== 'state' || !response.snapshot) {
      throw new Error(response?.status === 'error' ? response.message : 'daemon 返回了错误。')
    }
    if (response.snapshot.protocol !== PROTOCOL_VERSION) {
      throw new Error(
        `Daemon 协议版本为 ${response.snapshot.protocol}，与本窗口（需要 ${PROTOCOL_VERSION}）不一致。请重启或更新两个程序。`
      )
    }
    return response.snapshot
  })
}

function clearPollTimer() {
  if (state.pollTimer !== null) {
    window.clearTimeout(state.pollTimer)
    state.pollTimer = null
  }
}

function pollDelay(): number {
  if (state.offline) return 1400
  return fastPollSources.size > 0 ? 55 : 110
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

function showOffline(message: string) {
  state.offline = true
  state.offlineMessage = message
}

function hideOffline() {
  state.offline = false
  state.offlineMessage = ''
}

function applySnapshot(snapshot: Snapshot) {
  state.snapshot = snapshot
  state.failCount = 0
  state.ensureError = ''
  hideOffline()
}

async function pollOnce() {
  if (state.polling) {
    state.pollAgain = true
    return
  }
  if (!isTauriRuntime()) return

  state.polling = true
  const mutation = state.mutation
  let failure: unknown = null

  try {
    const snapshot = await invokeState({ op: 'snapshot' })
    if (mutation === state.mutation) {
      state.failCount = 0
      applySnapshot(snapshot)
    }
  } catch (error) {
    if (mutation === state.mutation) {
      failure = error
      state.failCount += 1
    }
  }

  state.polling = false

  if (failure && mutation === state.mutation) {
    const shouldShow = Boolean(state.snapshot) || state.failCount >= 3
    if (shouldShow) {
      showOffline(state.ensureError || offlineDetail(failure))
    }
  }

  if (state.pollAgain) {
    state.pollAgain = false
    schedulePoll(0)
  } else {
    schedulePoll(pollDelay())
  }
}

async function command(request: Request): Promise<Snapshot> {
  state.mutation += 1
  try {
    const snapshot = await invokeState(request)
    applySnapshot(snapshot)
    return snapshot
  } catch (error) {
    schedulePoll(0)
    throw error
  }
}

async function loadCatalog() {
  try {
    const items = await keyCatalog()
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

async function initDaemon() {
  if (started) return
  started = true

  if (!isTauriRuntime()) {
    showOffline('此界面需要在 Cool Gamepad 桌面应用中打开。')
    return
  }

  await loadCatalog()
  await startDaemon(false)
  kickPoll()
}

/**
 * Make sure the background daemon is running. `retry` gives a freshly spawned
 * daemon a moment to bind its named pipe before the next snapshot poll.
 */
async function startDaemon(retry: boolean): Promise<void> {
  try {
    await ensureDaemon()
    state.ensureError = ''
  } catch (error) {
    state.ensureError = errorText(error)
  }
  if (retry) {
    await new Promise((resolve) => window.setTimeout(resolve, 250))
    kickPoll()
  }
}

/** Add/remove a caller that needs the fast (55ms) poll cadence. */
function setFastPoll(source: string, active: boolean) {
  if (active) fastPollSources.add(source)
  else fastPollSources.delete(source)
}

const status = computed<'connecting' | 'online' | 'offline'>(() => {
  if (state.offline) return 'offline'
  return state.snapshot ? 'online' : 'connecting'
})

export function useDaemon() {
  return {
    state,
    status,
    initDaemon,
    command,
    startDaemon,
    kickPoll,
    pollOnce,
    setFastPoll,
    errorText,
  }
}

// Keep a single poll loop when Vite hot-reloads this module during development.
if (import.meta.hot) {
  import.meta.hot.dispose(() => {
    clearPollTimer()
    started = false
  })
}
