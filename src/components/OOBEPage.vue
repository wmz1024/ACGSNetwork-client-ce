<template>
  <n-config-provider :theme-overrides="themeOverrides">
    <div class="oobe-container">
      <n-card class="oobe-card" title="欢迎使用 ACGS Network">
        <template #header-extra>
          <n-tag type="info">首次运行设置</n-tag>
        </template>
        
        <n-space vertical size="large">
          <!-- 步骤指示器 -->
          <n-steps :current="currentStep" :status="stepStatus">
            <n-step title="环境检测" description="检查系统环境" />
            <n-step title="Java 环境" description="检查 Java 运行环境" />
            <n-step title="用户协议" description="阅读并同意用户协议" />
            <n-step title="完成设置" description="初始化完成" />
          </n-steps>

          <!-- 步骤 1: 环境检测 -->
          <div v-if="currentStep === 1" class="step-content">
            <n-alert type="info" title="环境检测中">
              正在检测系统环境和创建必要目录...
            </n-alert>
            <n-progress 
              type="line" 
              :percentage="envCheckProgress" 
              :status="envCheckProgress === 100 ? 'success' : 'default'"
            />
          </div>

          <!-- 步骤 2: Java 检测 -->
          <div v-if="currentStep === 2" class="step-content">
            <n-alert 
              v-if="javaVersion" 
              type="success" 
              :title="`检测到 Java ${javaVersion}`"
            >
              Java 环境检测通过，可以继续下一步。
            </n-alert>
            <n-alert 
              v-else 
              type="warning" 
              title="未检测到 Java 17+"
            >
              <template #default>
                <p>系统中未检测到 Java 17 或更高版本。</p>
                <p>请点击下面的按钮下载并安装 Java。</p>
                <n-button 
                  type="primary" 
                  @click="openJavaDownload"
                  style="margin-top: 10px;"
                >
                  下载 Java
                </n-button>
                <n-button 
                  type="default" 
                  @click="recheckJava"
                  style="margin-top: 10px; margin-left: 10px;"
                >
                  重新检测
                </n-button>
              </template>
            </n-alert>
          </div>

          <!-- 步骤 3: EULA -->
          <div v-if="currentStep === 3" class="step-content">
            <n-alert type="info" title="用户协议">
              请阅读并同意用户最终许可协议 (EULA) 以继续使用本软件。
            </n-alert>
            <n-space vertical>
              <n-button type="primary" @click="openEULA">
                查看用户协议 (EULA)
              </n-button>
              <n-checkbox v-model:checked="eulaAccepted">
                我已阅读并同意用户最终许可协议 (EULA)
              </n-checkbox>
            </n-space>
          </div>

          <!-- 步骤 4: 完成 -->
          <div v-if="currentStep === 4" class="step-content">
            <n-result status="success" title="设置完成！">
              <template #footer>
                <n-button type="primary" size="large" @click="completeSetup">
                  进入主界面
                </n-button>
              </template>
            </n-result>
          </div>

          <!-- 操作按钮 -->
          <div class="button-group" v-if="currentStep < 4">
            <n-button 
              v-if="currentStep > 1" 
              @click="previousStep"
            >
              上一步
            </n-button>
            <n-button 
              type="primary" 
              @click="nextStep"
              :disabled="!canProceed"
              :loading="isLoading"
            >
              {{ currentStep === 3 ? '完成设置' : '下一步' }}
            </n-button>
          </div>
        </n-space>
      </n-card>
    </div>
  </n-config-provider>
</template>

<script>
import { defineComponent, ref, computed, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { openUrl } from '@tauri-apps/plugin-opener'
import {
  NConfigProvider,
  NCard,
  NSpace,
  NSteps,
  NStep,
  NAlert,
  NProgress,
  NButton,
  NCheckbox,
  NResult,
  NTag,
  useMessage
} from 'naive-ui'

const themeOverrides = {
  common: {
    primaryColor: '#18a058'
  }
}

export default defineComponent({
  name: 'OOBEPage',
  components: {
    NConfigProvider,
    NCard,
    NSpace,
    NSteps,
    NStep,
    NAlert,
    NProgress,
    NButton,
    NCheckbox,
    NResult,
    NTag
  },
  emits: ['complete'],
  setup(props, { emit }) {
    const message = useMessage()
    
    const currentStep = ref(1)
    const stepStatus = ref('process')
    const envCheckProgress = ref(0)
    const javaVersion = ref(null)
    const eulaAccepted = ref(false)
    const isLoading = ref(false)

    // 计算是否可以继续下一步
    const canProceed = computed(() => {
      switch (currentStep.value) {
        case 1:
          return envCheckProgress.value === 100
        case 2:
          return javaVersion.value !== null
        case 3:
          return eulaAccepted.value
        default:
          return true
      }
    })

    // 环境检测
    const checkEnvironment = async () => {
      try {
        // 模拟进度更新
        envCheckProgress.value = 20
        
        // 创建 acgsnetwork 目录
        await invoke('create_acgsnetwork_dir')
        envCheckProgress.value = 100
        
        message.success('环境检测完成')
      } catch (error) {
        message.error(`环境检测失败: ${error}`)
        stepStatus.value = 'error'
      }
    }

    // 检测 Java
    const checkJava = async () => {
      try {
        const version = await invoke('check_java_version')
        javaVersion.value = version
        
        if (version) {
          message.success(`检测到 Java ${version}`)
        } else {
          message.warning('未检测到合适的 Java 版本')
        }
      } catch (error) {
        message.error(`Java 检测失败: ${error}`)
      }
    }

    // 重新检测 Java
    const recheckJava = () => {
      checkJava()
    }

    // 打开 Java 下载页面
    const openJavaDownload = async () => {
      try {
        await openUrl('https://go.acgstation.com/acgsnjava.html')
      } catch (error) {
        message.error('无法打开下载页面')
      }
    }

    // 打开 EULA 页面
    const openEULA = async () => {
      try {
        await openUrl('https://go.acgstation.com/eula.html')
      } catch (error) {
        message.error('无法打开协议页面')
      }
    }

    // 下一步
    const nextStep = async () => {
      if (!canProceed.value) return
      
      isLoading.value = true
      
      try {
        if (currentStep.value === 1) {
          // 进入步骤 2，检测 Java
          currentStep.value = 2
          await checkJava()
        } else if (currentStep.value === 2) {
          // 进入步骤 3，EULA
          currentStep.value = 3
        } else if (currentStep.value === 3) {
          // 完成设置
          currentStep.value = 4
        }
      } finally {
        isLoading.value = false
      }
    }

    // 上一步
    const previousStep = () => {
      if (currentStep.value > 1) {
        currentStep.value--
      }
    }

    // 完成设置
    const completeSetup = async () => {
      try {
        await invoke('complete_oobe')
        message.success('OOBE 设置完成！')
        emit('complete')
      } catch (error) {
        message.error(`完成设置失败: ${error}`)
      }
    }

    // 组件挂载时开始环境检测
    onMounted(() => {
      checkEnvironment()
    })

    return {
      themeOverrides,
      currentStep,
      stepStatus,
      envCheckProgress,
      javaVersion,
      eulaAccepted,
      isLoading,
      canProceed,
      nextStep,
      previousStep,
      recheckJava,
      openJavaDownload,
      openEULA,
      completeSetup
    }
  }
})
</script>

<style scoped>
.oobe-container {
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 100vh;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  padding: 20px;
}

.oobe-card {
  width: 100%;
  max-width: 800px;
  min-height: 500px;
}

.step-content {
  padding: 20px 0;
  min-height: 200px;
}

.button-group {
  display: flex;
  justify-content: space-between;
  margin-top: 20px;
}
</style>
