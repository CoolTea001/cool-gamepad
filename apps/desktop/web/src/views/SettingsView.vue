<script setup lang="ts">
import { computed, ref } from 'vue'
import { useToast } from '@nuxt/ui/composables'
import { useApp } from '@/composables/useApp'
import { useCaptureWizard } from '@/composables/useCaptureWizard'
import * as bridge from '@/lib/tauri'
import { errorText, sourceText } from '@/lib/labels'

const { state, command } = useApp()
const { startWizard } = useCaptureWizard()
const toast = useToast()

const snapshot = computed(() => state.snapshot)
const toggleLabel = computed(() => sourceText(snapshot.value?.toggle_combo_label) || '未设置')
const autostartBusy = ref(false)

async function onAutostart(value: boolean) {
  if (!snapshot.value || autostartBusy.value) return
  autostartBusy.value = true
  try {
    await command(() => bridge.setAutostart(value))
    toast.add({
      title: value ? '已设为登录时自动启动' : '已取消登录时自动启动',
      color: 'primary',
      icon: 'i-lucide-check',
    })
  } catch (error) {
    toast.add({ title: errorText(error), color: 'error', icon: 'i-lucide-triangle-alert' })
  } finally {
    autostartBusy.value = false
  }
}

async function onClearToggle() {
  try {
    await command(() => bridge.setToggleCombo(null))
  } catch (error) {
    toast.add({ title: errorText(error), color: 'error', icon: 'i-lucide-triangle-alert' })
  }
}

function onClose() {
  void bridge.closeWindow()
}

function onQuit() {
  void bridge.quitApp()
}
</script>

<template>
  <div>
    <PageHeader
      kicker="PREFERENCES"
      title="设置"
      lede="管理后台运行、开机启动，以及用长按手势开关映射。"
    />

    <div class="grid items-stretch gap-4 lg:grid-cols-2">
      <section class="flex flex-col rounded-md border border-default bg-elevated/30 p-4">
        <header class="mb-4">
          <h2 class="text-[15px] font-semibold text-highlighted">后台与启动</h2>
          <p class="mt-1 text-[11.5px] leading-relaxed text-dimmed">
            关闭配置窗口只会销毁窗口本身，托盘图标与映射会继续运行。
          </p>
        </header>

        <div class="flex flex-1 flex-col gap-4">
          <div class="flex items-center justify-between gap-4 border-b border-default pb-4">
            <span class="flex min-w-0 flex-col gap-1">
              <strong class="text-[13px] font-medium text-highlighted">登录时自动启动</strong>
              <small class="text-[11.5px] leading-relaxed text-muted">
                登录后直接进入托盘，不弹出窗口。
              </small>
            </span>
            <USwitch
              :model-value="Boolean(snapshot?.autostart)"
              :disabled="!snapshot || state.offline || autostartBusy"
              :loading="autostartBusy"
              color="primary"
              aria-label="登录时自动启动"
              @update:model-value="onAutostart"
            />
          </div>

          <div>
            <p class="mb-1.5 font-mono text-[10px] tracking-[0.16em] text-dimmed uppercase">配置文件</p>
            <code
              class="block rounded-md border border-default bg-default/40 px-3 py-2.5 font-mono text-[10.5px] leading-relaxed break-all text-dimmed"
            >
              {{ snapshot?.config_path || '—' }}
            </code>
          </div>

          <div class="mt-auto flex flex-wrap items-center gap-2 pt-1">
            <UButton color="neutral" variant="outline" size="sm" icon="i-lucide-door-closed" label="关闭窗口" @click="onClose" />
            <UButton color="neutral" variant="outline" size="sm" icon="i-lucide-power" label="退出应用" @click="onQuit" />
          </div>
        </div>
      </section>

      <section class="flex flex-col rounded-md border border-default bg-elevated/30 p-4">
        <header class="mb-2">
          <h2 class="text-[15px] font-semibold text-highlighted">按住切换</h2>
          <p class="mt-1 text-[11.5px] leading-relaxed text-dimmed">
            设置一个手柄组合，按住 2 秒即可开启或暂停映射。
          </p>
        </header>

        <div class="min-h-[42px] text-2xl font-semibold tracking-tight text-primary">{{ toggleLabel }}</div>
        <p class="mt-2 max-w-[46ch] text-xs leading-relaxed text-muted">
          映射暂停时也能触发。建议选择正常游戏中不会按到的组合。
        </p>

        <div class="mt-auto flex flex-wrap items-center gap-2 pt-4">
          <UButton color="primary" size="sm" icon="i-lucide-timer" label="设置手势" @click="startWizard('toggle')" />
          <UButton
            color="neutral"
            variant="outline"
            size="sm"
            label="清除"
            :disabled="!snapshot?.toggle_combo"
            @click="onClearToggle"
          />
        </div>
      </section>
    </div>
  </div>
</template>
