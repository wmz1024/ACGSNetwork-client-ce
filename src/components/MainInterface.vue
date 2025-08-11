<template>
  <n-config-provider :theme-overrides="themeOverrides">
    <div class="main-container">
      <n-layout class="app-layout" has-sider>
        <!-- 侧边栏 -->
        <n-layout-sider
          class="sidebar"
          bordered
          collapse-mode="width"
          :collapsed-width="64"
          :width="240"
          :collapsed="collapsed"
          show-trigger
          @collapse="collapsed = true"
          @expand="collapsed = false"
        >
          <div class="sidebar-header">
            <n-icon size="32" color="#18a058" v-if="collapsed">
              <svg viewBox="0 0 24 24">
                <path fill="currentColor" d="M12,2A10,10 0 0,0 2,12A10,10 0 0,0 12,22A10,10 0 0,0 22,12A10,10 0 0,0 12,2M11,16.5L6.5,12L7.91,10.59L11,13.67L16.59,8.09L18,9.5L11,16.5Z"/>
              </svg>
            </n-icon>
            <div v-else class="sidebar-title">
              <n-icon size="28" color="#18a058">
                <svg viewBox="0 0 24 24">
                  <path fill="currentColor" d="M12,2A10,10 0 0,0 2,12A10,10 0 0,0 12,22A10,10 0 0,0 22,12A10,10 0 0,0 12,2M11,16.5L6.5,12L7.91,10.59L11,13.67L16.59,8.09L18,9.5L11,16.5Z"/>
                </svg>
              </n-icon>
              <span class="title-text">ACGS Network</span>
            </div>
          </div>
          
          <n-menu
            :value="selectedKey"
            :options="menuOptions"
            :collapsed="collapsed"
            :collapsed-width="64"
            :collapsed-icon-size="22"
            @update:value="handleMenuSelect"
          />
        </n-layout-sider>

        <!-- 主内容区域 -->
        <n-layout class="main-layout">
          <!-- 头部标题栏 -->
          <n-layout-header class="header" bordered>
            <div class="header-content">
              <n-space align="center" justify="space-between">
                <div class="header-left">
                  <n-breadcrumb>
                    <n-breadcrumb-item>{{ currentPageTitle }}</n-breadcrumb-item>
                  </n-breadcrumb>
                </div>
                <div class="header-right">
                  <n-space align="center">
                    <n-tag type="success" v-if="cmclExists">CMCL 已就绪</n-tag>
                    <n-tag type="warning" v-else>CMCL 未安装</n-tag>
                    <n-button circle quaternary>
                      <template #icon>
                        <n-icon size="18">
                          <svg viewBox="0 0 24 24">
                            <path fill="currentColor" d="M12,15.5A3.5,3.5 0 0,1 8.5,12A3.5,3.5 0 0,1 12,8.5A3.5,3.5 0 0,1 15.5,12A3.5,3.5 0 0,1 12,15.5M19.43,12.97C19.47,12.65 19.5,12.33 19.5,12C19.5,11.67 19.47,11.34 19.43,11.03L21.54,9.37C21.73,9.22 21.78,8.95 21.66,8.73L19.66,5.27C19.54,5.05 19.27,4.96 19.05,5.05L16.56,6.05C16.04,5.66 15.5,5.32 14.87,5.07L14.5,2.42C14.46,2.18 14.25,2 14,2H10C9.75,2 9.54,2.18 9.5,2.42L9.13,5.07C8.5,5.32 7.96,5.66 7.44,6.05L4.95,5.05C4.73,4.96 4.46,5.05 4.34,5.27L2.34,8.73C2.22,8.95 2.27,9.22 2.46,9.37L4.57,11.03C4.53,11.34 4.5,11.67 4.5,12C4.5,12.33 4.53,12.65 4.57,12.97L2.46,14.63C2.27,14.78 2.22,15.05 2.34,15.27L4.34,18.73C4.46,18.95 4.73,19.03 4.95,18.95L7.44,17.94C7.96,18.34 8.5,18.68 9.13,18.93L9.5,21.58C9.54,21.82 9.75,22 10,22H14C14.25,22 14.46,21.82 14.5,21.58L14.87,18.93C15.5,18.68 16.04,18.34 16.56,17.94L19.05,18.95C19.27,19.03 19.54,18.95 19.66,18.73L21.66,15.27C21.78,15.05 21.73,14.78 21.54,14.63L19.43,12.97Z"/>
                          </svg>
                        </n-icon>
                      </template>
                    </n-button>
                  </n-space>
                </div>
              </n-space>
            </div>
          </n-layout-header>

          <!-- 主要内容 -->
          <n-layout-content class="content" content-style="padding: 24px;">
            <!-- 首页内容 -->
            <div v-if="selectedKey === 'home'" class="page-content">
              <n-grid cols="1 s:2 m:3 l:4" responsive="screen" :x-gap="20" :y-gap="20">
                <!-- CMCL 状态卡片 -->
                <n-grid-item>
                  <n-card class="status-card" hoverable>
                    <n-space vertical align="center">
                      <n-icon size="40" :color="cmclExists ? '#18a058' : '#f0a020'">
                        <svg viewBox="0 0 24 24">
                          <path fill="currentColor" d="M14,2H6A2,2 0 0,0 4,4V20A2,2 0 0,0 6,22H18A2,2 0 0,0 20,20V8L14,2M18,20H6V4H13V9H18V20Z"/>
                        </svg>
                      </n-icon>
                      <n-text strong>CMCL 核心</n-text>
                      <n-text depth="3" v-if="cmclExists">{{ formatFileSize(cmclSize) }}</n-text>
                      <n-button 
                        v-if="!cmclExists" 
                        type="primary" 
                        size="small" 
                        :loading="downloading"
                        @click="downloadCMCL"
                      >
                        {{ downloading ? '下载中...' : '下载 CMCL' }}
                      </n-button>
                    </n-space>
                  </n-card>
                </n-grid-item>

                <!-- 快速启动卡片 -->
                <n-grid-item>
                  <n-card class="action-card" hoverable>
                    <n-space vertical align="center">
                      <n-icon size="40" color="#18a058">
                        <svg viewBox="0 0 24 24">
                          <path fill="currentColor" d="M8,5.14V19.14L19,12.14L8,5.14Z"/>
                        </svg>
                      </n-icon>
                      <n-text strong>快速启动</n-text>
                      <n-button type="primary" size="small" :disabled="!cmclExists">
                        启动游戏
                      </n-button>
                    </n-space>
                  </n-card>
                </n-grid-item>

                <!-- 版本管理卡片 -->
                <n-grid-item>
                  <n-card class="action-card" hoverable>
                    <n-space vertical align="center">
                      <n-icon size="40" color="#2080f0">
                        <svg viewBox="0 0 24 24">
                          <path fill="currentColor" d="M12,2A10,10 0 0,0 2,12A10,10 0 0,0 12,22A10,10 0 0,0 22,12A10,10 0 0,0 12,2M12,4A8,8 0 0,1 20,12A8,8 0 0,1 12,20A8,8 0 0,1 4,12A8,8 0 0,1 12,4M12,6A6,6 0 0,0 6,12A6,6 0 0,0 12,18A6,6 0 0,0 18,12A6,6 0 0,0 12,6M12,8A4,4 0 0,1 16,12A4,4 0 0,1 12,16A4,4 0 0,1 8,12A4,4 0 0,1 12,8Z"/>
                        </svg>
                      </n-icon>
                      <n-text strong>版本管理</n-text>
                      <n-button size="small">
                        管理版本
                      </n-button>
                    </n-space>
                  </n-card>
                </n-grid-item>

                <!-- 模组管理卡片 -->
                <n-grid-item>
                  <n-card class="action-card" hoverable>
                    <n-space vertical align="center">
                      <n-icon size="40" color="#7c3aed">
                        <svg viewBox="0 0 24 24">
                          <path fill="currentColor" d="M12,2L2,7V10C2,16 6,20.5 12,22C18,20.5 22,16 22,10V7L12,2M12,4.14L20,8.14V10C20,15.05 17.09,18.81 12,20C6.91,18.81 4,15.05 4,10V8.14L12,4.14Z"/>
                        </svg>
                      </n-icon>
                      <n-text strong>模组管理</n-text>
                      <n-button size="small">
                        管理模组
                      </n-button>
                    </n-space>
                  </n-card>
                </n-grid-item>
              </n-grid>

              <!-- 最近动态 -->
              <n-card title="最近动态" class="recent-card" style="margin-top: 24px;">
                <n-list>
                  <n-list-item>
                    <n-space align="center">
                      <n-avatar color="#18a058">
                        <n-icon>
                          <svg viewBox="0 0 24 24">
                            <path fill="currentColor" d="M12,2A10,10 0 0,0 2,12A10,10 0 0,0 12,22A10,10 0 0,0 22,12A10,10 0 0,0 12,2M11,16.5L6.5,12L7.91,10.59L11,13.67L16.59,8.09L18,9.5L11,16.5Z"/>
                          </svg>
                        </n-icon>
                      </n-avatar>
                      <div>
                        <n-text strong>欢迎使用 ACGSNetwork 启动器</n-text>
                        <n-text depth="3" style="display: block; font-size: 12px;">
                          启动器已成功初始化
                        </n-text>
                      </div>
                    </n-space>
                  </n-list-item>
                </n-list>
              </n-card>
            </div>

            <!-- 其他页面内容占位 -->
            <div v-else class="page-content">
              <n-result status="info" title="功能开发中" description="该功能正在开发中，敬请期待！">
                <template #footer>
                  <n-button @click="selectedKey = 'home'">返回首页</n-button>
                </template>
              </n-result>
            </div>
          </n-layout-content>
        </n-layout>
      </n-layout>
    </div>
  </n-config-provider>
</template>

<script>
import { defineComponent, ref, onMounted, computed, h } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import {
  NConfigProvider,
  NLayout,
  NLayoutHeader,
  NLayoutContent,
  NLayoutSider,
  NCard,
  NSpace,
  NIcon,
  NText,
  NButton,
  NTag,
  NMenu,
  NBreadcrumb,
  NBreadcrumbItem,
  NGrid,
  NGridItem,
  NList,
  NListItem,
  NAvatar,
  NResult,
  useMessage
} from 'naive-ui'

const themeOverrides = {
  common: {
    primaryColor: '#18a058'
  }
}

// 创建菜单图标
function renderIcon(icon) {
  return () => h(NIcon, null, { default: () => h(icon) })
}

// SVG 图标组件
const HomeIcon = () => h('svg', { viewBox: '0 0 24 24' }, [
  h('path', { fill: 'currentColor', d: 'M10,20V14H14V20H19V12H22L12,3L2,12H5V20H10Z' })
])

const GameIcon = () => h('svg', { viewBox: '0 0 24 24' }, [
  h('path', { fill: 'currentColor', d: 'M8,5.14V19.14L19,12.14L8,5.14Z' })
])

const VersionIcon = () => h('svg', { viewBox: '0 0 24 24' }, [
  h('path', { fill: 'currentColor', d: 'M12,2A10,10 0 0,0 2,12A10,10 0 0,0 12,22A10,10 0 0,0 22,12A10,10 0 0,0 12,2M12,4A8,8 0 0,1 20,12A8,8 0 0,1 12,20A8,8 0 0,1 4,12A8,8 0 0,1 12,4Z' })
])

const ModIcon = () => h('svg', { viewBox: '0 0 24 24' }, [
  h('path', { fill: 'currentColor', d: 'M12,2L2,7V10C2,16 6,20.5 12,22C18,20.5 22,16 22,10V7L12,2M12,4.14L20,8.14V10C20,15.05 17.09,18.81 12,20C6.91,18.81 4,15.05 4,10V8.14L12,4.14Z' })
])

const SettingsIcon = () => h('svg', { viewBox: '0 0 24 24' }, [
  h('path', { fill: 'currentColor', d: 'M12,15.5A3.5,3.5 0 0,1 8.5,12A3.5,3.5 0 0,1 12,8.5A3.5,3.5 0 0,1 15.5,12A3.5,3.5 0 0,1 12,15.5M19.43,12.97C19.47,12.65 19.5,12.33 19.5,12C19.5,11.67 19.47,11.34 19.43,11.03L21.54,9.37C21.73,9.22 21.78,8.95 21.66,8.73L19.66,5.27C19.54,5.05 19.27,4.96 19.05,5.05L16.56,6.05C16.04,5.66 15.5,5.32 14.87,5.07L14.5,2.42C14.46,2.18 14.25,2 14,2H10C9.75,2 9.54,2.18 9.5,2.42L9.13,5.07C8.5,5.32 7.96,5.66 7.44,6.05L4.95,5.05C4.73,4.96 4.46,5.05 4.34,5.27L2.34,8.73C2.22,8.95 2.27,9.22 2.46,9.37L4.57,11.03C4.53,11.34 4.5,11.67 4.5,12C4.5,12.33 4.53,12.65 4.57,12.97L2.46,14.63C2.27,14.78 2.22,15.05 2.34,15.27L4.34,18.73C4.46,18.95 4.73,19.03 4.95,18.95L7.44,17.94C7.96,18.34 8.5,18.68 9.13,18.93L9.5,21.58C9.54,21.82 9.75,22 10,22H14C14.25,22 14.46,21.82 14.5,21.58L14.87,18.93C15.5,18.68 16.04,18.34 16.56,17.94L19.05,18.95C19.27,19.03 19.54,18.95 19.66,18.73L21.66,15.27C21.78,15.05 21.73,14.78 21.54,14.63L19.43,12.97Z' })
])

export default defineComponent({
  name: 'MainInterface',
  components: {
    NConfigProvider,
    NLayout,
    NLayoutHeader,
    NLayoutContent,
    NLayoutSider,
    NCard,
    NSpace,
    NIcon,
    NText,
    NButton,
    NTag,
    NMenu,
    NBreadcrumb,
    NBreadcrumbItem,
    NGrid,
    NGridItem,
    NList,
    NListItem,
    NAvatar,
    NResult
  },
  setup() {
    const message = useMessage()
    const collapsed = ref(false)
    const selectedKey = ref('home')
    const cmclExists = ref(false)
    const cmclSize = ref(0)
    const downloading = ref(false)

    // 菜单选项
    const menuOptions = [
      {
        label: '首页',
        key: 'home',
        icon: renderIcon(HomeIcon)
      },
      {
        label: '快速启动',
        key: 'launch',
        icon: renderIcon(GameIcon)
      },
      {
        label: '版本管理',
        key: 'versions',
        icon: renderIcon(VersionIcon)
      },
      {
        label: '模组管理',
        key: 'mods',
        icon: renderIcon(ModIcon)
      },
      {
        type: 'divider'
      },
      {
        label: '设置',
        key: 'settings',
        icon: renderIcon(SettingsIcon)
      }
    ]

    // 当前页面标题
    const currentPageTitle = computed(() => {
      const page = menuOptions.find(item => item.key === selectedKey.value)
      return page ? page.label : '首页'
    })

    // 菜单选择处理
    const handleMenuSelect = (key) => {
      selectedKey.value = key
    }

    // 检查 CMCL 状态
    const checkCMCLStatus = async () => {
      try {
        cmclExists.value = await invoke('check_cmcl_exists')
        if (cmclExists.value) {
          cmclSize.value = await invoke('get_cmcl_size')
        }
      } catch (error) {
        console.error('检查 CMCL 状态失败:', error)
      }
    }

    // 下载 CMCL
    const downloadCMCL = async () => {
      downloading.value = true
      try {
        await invoke('download_cmcl')
        message.success('CMCL 下载完成！')
        await checkCMCLStatus()
      } catch (error) {
        message.error(`下载失败: ${error}`)
      } finally {
        downloading.value = false
      }
    }

    // 格式化文件大小
    const formatFileSize = (bytes) => {
      if (bytes === 0) return '0 B'
      const k = 1024
      const sizes = ['B', 'KB', 'MB', 'GB']
      const i = Math.floor(Math.log(bytes) / Math.log(k))
      return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i]
    }

    // 组件挂载时检查状态
    onMounted(() => {
      checkCMCLStatus()
    })

    return {
      themeOverrides,
      collapsed,
      selectedKey,
      menuOptions,
      currentPageTitle,
      cmclExists,
      cmclSize,
      downloading,
      handleMenuSelect,
      downloadCMCL,
      formatFileSize
    }
  }
})
</script>

<style scoped>
.main-container {
  height: 100vh;
  background: #f5f7fa;
}

.app-layout {
  height: 100vh;
}

.sidebar {
  background: #fff;
  border-right: 1px solid #e8e8e8;
}

.sidebar-header {
  padding: 16px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-bottom: 1px solid #e8e8e8;
  min-height: 64px;
}

.sidebar-title {
  display: flex;
  align-items: center;
  gap: 8px;
}

.title-text {
  font-weight: bold;
  font-size: 16px;
  color: #333;
}

.main-layout {
  background: #f5f7fa;
}

.header {
  background: #fff;
  border-bottom: 1px solid #e8e8e8;
  padding: 0;
}

.header-content {
  padding: 0 24px;
  height: 64px;
  display: flex;
  align-items: center;
}

.content {
  background: #f5f7fa;
  overflow: auto;
}

.page-content {
  max-width: 1200px;
  margin: 0 auto;
}

.status-card {
  text-align: center;
  height: 140px;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.3s ease;
}

.status-card:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
}

.action-card {
  text-align: center;
  height: 140px;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.3s ease;
}

.action-card:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
}

.recent-card {
  transition: all 0.3s ease;
}
</style>
