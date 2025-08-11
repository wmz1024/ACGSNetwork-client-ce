<template>
  <!-- 加载状态 -->
  <div v-if="isLoading" class="loading-container">
    <n-spin size="large">
      <template #description>
        正在初始化应用...
      </template>
    </n-spin>
  </div>
  
  <!-- OOBE 页面 -->
  <OOBEPage v-else-if="showOOBE" @complete="onOOBEComplete" />
  
  <!-- 主界面 -->
  <MainInterface v-else />
</template>

<script>
import { defineComponent, ref, onMounted } from "vue";
import { invoke } from '@tauri-apps/api/core';
import { NSpin, useMessage } from "naive-ui";
import OOBEPage from './OOBEPage.vue';
import MainInterface from './MainInterface.vue';

export default defineComponent({
  name: 'AppContent',
  components: {
    NSpin,
    OOBEPage,
    MainInterface
  },
  setup() {
    const message = useMessage();
    const isLoading = ref(true);
    const showOOBE = ref(false);

    // 检查是否需要显示 OOBE
    const checkOOBEStatus = async () => {
      try {
        const oobeCompleted = await invoke('check_oobe_completed');
        
        if (!oobeCompleted) {
          showOOBE.value = true;
        }
        
        isLoading.value = false;
      } catch (error) {
        console.error('检查 OOBE 状态失败:', error);
        message.error('应用初始化失败');
        isLoading.value = false;
      }
    };

    // OOBE 完成回调
    const onOOBEComplete = () => {
      showOOBE.value = false;
      message.success('欢迎使用 ACGS Network！');
    };

    // 组件挂载时检查 OOBE 状态
    onMounted(() => {
      // 延迟一小段时间以显示加载状态
      setTimeout(() => {
        checkOOBEStatus();
      }, 1000);
    });

    return {
      isLoading,
      showOOBE,
      onOOBEComplete
    };
  }
});
</script>

<style scoped>
.loading-container {
  display: flex;
  justify-content: center;
  align-items: center;
  height: 100vh;
}
</style>
