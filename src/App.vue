<template>
  <div id="app">
    <n-config-provider>
      <n-message-provider>
        <AppContent />
      </n-message-provider>
    </n-config-provider>
  </div>
</template>

<script>
import { defineComponent } from "vue";
import { NConfigProvider, NMessageProvider } from "naive-ui";
import AppContent from './components/AppContent.vue';

export default defineComponent({
  name: 'App',
  components: {
    NConfigProvider,
    NMessageProvider,
    AppContent
  }
});
</script>

<style>
#app {
  margin: 0;
  padding: 0;
  min-height: 100vh;
}



/* 全局样式重置 */
* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Roboto', 'Oxygen',
    'Ubuntu', 'Cantarell', 'Fira Sans', 'Droid Sans', 'Helvetica Neue',
    sans-serif;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
}
</style>
