<script setup lang="ts">
import { useRepo } from "../stores/repo";
import { desktop } from "../lib/tauri";
import AppIcon from "../components/AppIcon.vue";
const repo = useRepo();
defineEmits<{ open: []; recent: [path: string] }>();
</script>
<template>
  <main class="welcome">
    <div class="welcome-layout">
      <section class="welcome-intro">
        <div class="welcome-badge">
          <span class="status-dot" />为本地开发而造
        </div>
        <h1>每一次变更，<br /><span>都清晰可见。</span></h1>
        <p class="welcome-sub">
          从一行代码到一次提交。<br />浏览、审阅、编辑，在熟悉的工作流里保持专注。
        </p>
        <button
          class="primary open-project"
          :disabled="!desktop || repo.busy"
          @click="$emit('open')"
        >
          <AppIcon name="folder" />打开项目文件夹<AppIcon name="arrow" />
        </button>
        <p class="open-hint">支持代码仓库与普通文件夹 <kbd>Ctrl + O</kbd></p>
        <p v-if="!desktop" class="browser-note">
          当前为界面预览，请在桌面应用中打开本地项目。
        </p>
        <div class="welcome-trust">
          <AppIcon name="shield" :size="16" /><span
            >代码留在本机，专注每一次改动</span
          >
        </div>
      </section>
      <section class="welcome-preview" aria-label="代码差异展示示例">
        <div class="preview-toolbar">
          <div class="preview-dots"><i /><i /><i /></div>
          <span>代码审阅</span><AppIcon name="split" :size="15" />
        </div>
        <div class="preview-file">
          <AppIcon name="file" :size="16" />欢迎使用.ts<span
            class="spacer"
          /><span class="preview-example">差异示例</span>
        </div>
        <div class="preview-code">
          <div><span>1</span><code>// 让每一次改动都有迹可循</code></div>
          <div><span>2</span><code>const 工作区 = 打开项目();</code></div>
          <div class="deleted">
            <span>3</span><code>− 工作区.查看代码();</code>
          </div>
          <div class="added">
            <span>3</span><code>+ 工作区.清晰呈现每一处变更();</code>
          </div>
          <div><span>4</span><code></code></div>
          <div><span>5</span><code>提交({ 说明: "准备好下一步" });</code></div>
        </div>
        <div class="preview-footer">
          <span><AppIcon name="check" :size="15" />从容审阅，安心提交</span
          ><span class="status-dot" />
        </div>
        <div class="preview-caption">
          <AppIcon name="branch" />
          <div>
            <strong>变更有上下文，提交更有把握</strong>
            <p>左右对照 · 语法高亮 · 内置编辑器</p>
          </div>
        </div>
      </section>
      <section class="recent">
        <div class="section-heading">
          <div>
            <h2>最近项目</h2>
            <p>从上次停下的地方继续</p>
          </div>
          <span class="count">{{ repo.recent.length }} 个项目</span>
        </div>
        <div v-if="!repo.recent.length" class="recent-empty">
          <div class="recent-empty-icon">
            <AppIcon name="folder" :size="25" />
          </div>
          <div>
            <strong>你的下一个项目，从这里开始</strong>
            <p>打开文件夹后，最近使用的项目会显示在这里。</p>
          </div>
        </div>
        <button
          v-for="item in repo.recent"
          :key="item.path"
          class="recent-row"
          @click="$emit('recent', item.path)"
        >
          <span class="project-icon"
            ><AppIcon :name="item.isGit ? 'branch' : 'folder'" /></span
          ><span
            ><strong>{{
              item.path.replace(/\\/g, "/").split("/").pop()
            }}</strong
            ><small>{{ item.path }}</small></span
          ><span class="spacer" /><span class="project-type">{{
            item.isGit ? "代码仓库" : "文件夹"
          }}</span
          ><AppIcon name="arrow" :size="16" />
        </button>
      </section>
      <div class="welcome-footer">
        <span><AppIcon name="branch" :size="16" />原生版本管理</span
        ><span><AppIcon name="code" :size="16" />多语言编辑</span
        ><span><AppIcon name="terminal" :size="16" />内置终端</span
        ><span class="spacer" /><span>简单一点，专注一点。</span>
      </div>
    </div>
  </main>
</template>
