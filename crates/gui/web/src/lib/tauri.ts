import { invoke } from '@tauri-apps/api/core'
import type { KeyOption, Request, Response } from '@/types/protocol'

/** True while the page is hosted by the Tauri WebView (not a plain browser preview). */
export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

export function daemonCall(request: Request): Promise<Response> {
  return invoke<Response>('daemon_call', { request })
}

export function keyCatalog(): Promise<KeyOption[]> {
  return invoke<KeyOption[]>('key_catalog')
}

export function ensureDaemon(): Promise<boolean> {
  return invoke<boolean>('ensure_daemon')
}
