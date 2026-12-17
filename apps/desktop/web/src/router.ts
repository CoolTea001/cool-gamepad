import { createRouter, createWebHashHistory } from 'vue-router'
import MappingsView from '@/views/MappingsView.vue'
import InputView from '@/views/InputView.vue'
import SettingsView from '@/views/SettingsView.vue'
import TestView from '@/views/TestView.vue'

declare module 'vue-router' {
  interface RouteMeta {
    title?: string
    fullBleed?: boolean
  }
}

export const router = createRouter({
  /**
   * Route changes inside a Tauri webview keep the scroll container alive, so
   * without this a page opened from a scrolled list would start halfway down.
   */
  scrollBehavior() {
    return { top: 0 }
  },
  // Tauri serves the generated files through its local asset protocol. Hash
  // routes keep deep links refresh-safe there without a server-side fallback.
  history: createWebHashHistory(),
  routes: [
    { path: '/', redirect: '/mappings' },
    {
      path: '/mappings',
      name: 'mappings',
      component: MappingsView,
      meta: { title: '输入映射' },
    },
    {
      path: '/input',
      name: 'input',
      component: InputView,
      meta: { title: '输入检测', fullBleed: true },
    },
    {
      path: '/settings',
      name: 'settings',
      component: SettingsView,
      meta: { title: '设置' },
    },
    {
      path: '/test',
      name: 'test',
      component: TestView,
      meta: { title: '模拟手柄' },
    },
    { path: '/:pathMatch(.*)*', redirect: '/mappings' },
  ],
})
