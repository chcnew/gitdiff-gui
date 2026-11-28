# GitDiff 技术栈与实现说明

本文依据当前仓库源码与配置整理，描述已实现的功能和实现方式。依赖版本为配置文件中的声明范围，实际解析版本以 `bun.lock`、`src-tauri/Cargo.lock` 为准。

## 1. 项目定位

GitDiff 是面向 Windows 的本地轻量 Git 图形客户端，同时提供文件浏览、文本编辑、文件搜索和内置终端。应用采用 **Tauri 2 桌面容器 + Vue 3 前端 + Rust 本地后端 + 系统 Git CLI** 的架构。

- Git 仓库：支持变更列表、暂存、取消暂存、提交、丢弃修改、分支切换与创建、历史查看、Pull 和 Push。
- 普通文件夹：可以打开并使用文件浏览、编辑、搜索等功能；变更、提交和历史等 Git 功能不可用。
- 数据主要保存在本地文件、WebView 的 `localStorage` 和运行时内存中，没有独立的业务服务器或数据库。
- 当前打包目标为 Windows NSIS；源码中的部分非 Windows 分支不代表已经完成其他平台的验证。

## 2. 技术栈

### 2.1 前端与开发工具

| 技术 | 声明版本 | 用途 |
| --- | --- | --- |
| Vue | `^3.5.13` | 单文件组件、Composition API、响应式界面 |
| TypeScript | `~5.6.2` | 前端类型约束、IPC 数据结构定义 |
| Pinia | `^4.0.2` | 仓库、变更、文件、历史、终端及布局等状态管理 |
| Vite | `^6.0.3` | 开发服务器、热更新和前端资源构建 |
| `@vitejs/plugin-vue` | `^5.2.1` | Vue 单文件组件编译 |
| `vue-tsc` | `^2.1.10` | 构建前进行 Vue / TypeScript 类型检查 |
| CodeMirror | 6 系列 | 文本编辑、撤销重做、语言解析、主题与缩进 |
| `@lezer/highlight` | `^1.2.3` | 基于语法树生成差异代码高亮 |
| `style-mod` | `^4.1.4` | 挂载代码高亮样式 |
| `diff` | `^9.0.0` | 仅有左右文本时的行差异计算后备路径 |
| xterm.js / addon-fit | `^6.0.0` / `^0.11.0` | 终端显示、键盘输入和尺寸适配 |
| Tauri 前端 API / CLI | 2 系列 | 本地命令调用、事件订阅和桌面开发构建 |

样式使用原生 CSS、Vue scoped 样式和 CSS 变量。应用通过状态切换欢迎页与工作区，以及差异、编辑器和历史差异视图，没有引入 Vue Router。

项目提供 npm 脚本，同时提交了 Bun 锁文件；前端测试使用 `bun:test`。Python、`rcedit` 和图标相关 npm 包用于图标维护，不参与主要业务逻辑。

### 2.2 桌面后端

| 技术 | 声明版本 | 用途 |
| --- | --- | --- |
| Rust | Edition 2021 | 本地命令、文件系统、Git 进程与终端会话管理 |
| Tauri / tauri-build | 2 系列 | 桌面窗口、前后端 IPC、应用构建 |
| dialog / opener 插件 | 2 系列 | 系统对话框及打开资源能力 |
| tauri-plugin-log | `2.9.0` | 标准输出及文件日志 |
| serde / serde_json | 1 系列 | IPC 数据与本地 JSON 的序列化、反序列化 |
| notify | 8 系列 | 仓库目录的递归文件变更监听 |
| portable-pty | `0.9.0` | 创建伪终端并连接本地 Shell |
| parking_lot / once_cell | `0.12` / 1 系列 | 共享状态加锁及延迟初始化 |
| chrono | `0.4` | 最近项目的打开时间记录 |
| log | `0.4.33` | Rust 分级日志接口 |
| 系统 Git | 外部安装 | 实际执行状态、差异、提交、分支和远程操作 |

Windows 运行界面依赖 WebView2，安装包配置采用下载引导程序的方式安装该运行时。

## 3. 目录结构与职责

```text
src/
  main.ts                    Vue 与 Pinia 初始化
  App.vue                    全局外壳、主题、日志、欢迎页与工作区切换
  views/                     WelcomeView、WorkspaceView
  components/                变更树、差异视图、文件编辑器、历史及终端等
  stores/                    按业务领域拆分的 Pinia Store
  lib/
    tauri.ts                 前端调用 Rust 命令的统一入口
    types.ts                 前后端传输类型
    sideBySide.ts            统一补丁解析、左右行对齐、差异块计算
    diffHighlight.ts         语法解析、高亮 HTML 与转义
    diffHighlight.worker.ts  后台高亮 Worker 入口
    languages.ts             扩展名、语言解析器和缩进映射
    cmTheme.ts               编辑器及差异高亮的主题定义
    changeTree.ts            变更目录组织与路径判断
    fileNameMatch.ts         文件名排序、模糊匹配及命中标记
    fileMenu.ts              文件右键菜单相关逻辑
  styles/main.css            全局样式及主题变量
src-tauri/
  src/lib.rs                 插件、终端共享状态与命令注册
  src/main.rs                桌面程序入口
  src/git/                   Git 子进程封装及输出解析
  src/commands/              Git、仓库、文件、剪贴板及终端命令
  src/watcher.rs             文件监听与 repo-changed 事件
  src/recent.rs              最近项目 JSON 持久化
  src/log_path.rs            日志目录选择与可写性探测
  tauri.conf.json            窗口、资源构建、NSIS 安装包配置
  capabilities/default.json  主窗口插件能力配置
tests/                       Bun 前端测试
scripts/                     图标处理、源码文档导出等辅助脚本
```

## 4. 分层架构与通信

界面操作的主要调用链为：**Vue 组件 → Pinia Store → `api` 封装 → Tauri `invoke` → Rust command → Git / 文件系统 / PTY**。后端通知则通过 Tauri 事件返回前端。

### 4.1 前端状态分工

| Store | 主要职责 |
| --- | --- |
| `repo` | 当前路径、是否为 Git 仓库、Git 可用性、最近项目、Toast |
| `changes` | 变更分类、选中文件、差异缓存、暂存、提交及丢弃操作 |
| `files` | 文件树、标签页、未保存状态、编辑器状态、内容及文件名查询 |
| `history` | 提交列表、提交文件列表、历史差异与缓存 |
| `branches` | 分支列表、当前分支及切换、创建操作 |
| `terminals` | 终端标签、名称、顺序、固定配置和启动目录 |
| `ui` | 面板开关、宽度、分区比例、当前中央视图 |
| `theme` | 深浅主题、系统初始偏好、本地主题记忆 |
| `log` / `confirm` | 应用内操作日志、统一确认弹窗 |

### 4.2 IPC 约定

- [`src/lib/tauri.ts`](../src/lib/tauri.ts) 将各命令包装为带返回类型的函数，例如 `gitStatus()`、`gitDiffSides()`、`searchText()`。
- [`src/lib/types.ts`](../src/lib/types.ts) 定义 `FileChange`、`DiffSides`、`CommitInfo` 等前端类型；Rust 结构体通过 Serde 输出对应字段，常用 `camelCase`。
- [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) 使用 `generate_handler!` 注册命令，并通过 `.manage()` 注入终端会话状态。
- 常规失败以 `Result<T, String>` 返回，前端通过 Promise 异常处理并显示提示。
- `repo-changed` 通知仓库目录变化；`terminal-data` 和 `terminal-exit` 分别传递终端输出和退出事件。

多数 Git 命令当前是同步 Rust command，内部等待 `Command::output()`。内容搜索则明确使用异步 command 与 `spawn_blocking`；文件监听、PTY 输出使用独立线程。前端的 Promise 调用并不意味着全部后端工作都已异步化。

## 5. 核心功能实现

### 5.1 启动与打开项目

1. `main.ts` 创建 Vue 应用并安装 Pinia。
2. `App.vue` 初始化主题，检查 `git --version`，读取最近项目。
3. 打开目录时，Rust 检查目录有效性，并用 `git rev-parse --is-inside-work-tree` 判断是否属于 Git 工作区。
4. Git 目录通过 `--show-toplevel` 定位仓库根目录；普通目录进行路径规范化。
5. 更新最近项目。Git 仓库启动目录监听，普通目录停止旧监听并进入文件编辑相关界面。
6. 工作区初次加载文件树；Git 仓库同时加载变更、历史和分支。

源码入口：[`repo.rs`](../src-tauri/src/commands/repo.rs)、[`repo.ts`](../src/stores/repo.ts)、[`WorkspaceView.vue`](../src/views/WorkspaceView.vue)。

### 5.2 Git 执行、状态与写操作

[`git/mod.rs`](../src-tauri/src/git/mod.rs) 统一创建 `git --no-pager` 子进程，设置工作目录，以参数数组传参并收集退出码、标准输出与标准错误。Windows 下使用 `CREATE_NO_WINDOW` 避免额外控制台窗口。

执行环境设置 `GIT_TERMINAL_PROMPT=0`、`GIT_OPTIONAL_LOCKS=0`、`LANG=C` 和 `LC_ALL=C`。远程操作使用本机已有的 Git 凭据配置，应用没有提供单独的账号登录或交互式凭据输入流程。

| 操作 | 主要命令 / 处理 |
| --- | --- |
| 获取状态 | `git -c core.quotepath=false status --porcelain=v1 -uall`，可追加路径过滤 |
| 暂存 | `git add -- <paths>` |
| 取消暂存 | `git restore --staged -- <paths>` |
| 提交 | 校验消息非空、暂存区非空，再调用 `git commit -m <message>` |
| 列出 / 切换分支 | `git branch --list` / `git checkout <branch>` |
| 创建并切换分支 | `git checkout -b <name>` |
| 推送 / 拉取 | `git push` / `git pull --rebase=false` |
| 历史 | `git log` 自定义字段格式；当前界面请求最近 100 条 |
| 提交文件列表 | `git show --name-status --pretty=format: <hash>` |

状态解析位于 [`git/parse.rs`](../src-tauri/src/git/parse.rs)：分别读取 index 与 worktree 状态，生成 `staged`、`unstaged` 和 `untracked` 条目。同一文件可同时出现在暂存与未暂存区域。历史记录使用 `\x1e` 分隔记录、`\x1f` 分隔字段，文件列表支持解析重命名的旧路径和新路径。

丢弃操作单独实现在 [`git_discard.rs`](../src-tauri/src/commands/git_discard.rs)：工作区已跟踪文件通过 `restore --worktree` 恢复，未跟踪路径直接删除；暂存区域先尝试同时恢复 index 与工作区，失败后存在取消暂存再删除路径的后备处理。该操作涉及实际文件恢复和删除，不能等同于“取消暂存”。

### 5.3 差异获取与左右展示

工作区与历史差异共用 [`FileDiffView.vue`](../src/components/FileDiffView.vue)，外围分别由 `DiffViewer.vue` 和 `HistoryDiffView.vue` 连接对应 Store。

后端 [`git_diff.rs`](../src-tauri/src/commands/git_diff.rs) 直接让 Git 计算补丁：

- 暂存文件：`git diff --cached`，展示 HEAD 与暂存区差异。
- 未暂存文件：`git diff`，展示 index 与工作区差异。
- 未跟踪文件：`git diff --no-index` 与空设备比较；Windows 使用 `NUL`。
- 历史文件：`git show --pretty=format: <commit> -- <path>` 获取该提交的文件补丁。
- 二进制文件通过补丁标识识别，界面显示二进制状态。

当前主要传输 `DiffSides.patch`；结构中的 `left`、`right` 字段保留，但这些后端接口返回空字符串。前端优先以 [`sideBySide.ts`](../src/lib/sideBySide.ts) 解析 Git 已生成的 unified patch，依据 hunk 行号和增删前缀生成对齐行，避免再次进行 JavaScript 全文差异计算。仅提供左右全文时，才使用 `diffLines()` 后备路径。

左右模式请求 `--unified=99999` 的大范围上下文；未暂存或未跟踪文件在工作区大小超过 **1,500,000 字节**时改用 3 行上下文。统一模式另取 `--unified=3` 补丁并按需加载；这项文件大小降级当前没有覆盖暂存和历史差异。

展示层提供左右滚动同步、差异块导航和虚拟滚动。左右行集合最多 20,000 行，固定行高 20px，额外预渲染 50 行；统一视图截取补丁的前 2,500 行展示。工作区与历史 Store 各保存最多 24 项差异缓存，并使用请求序号避免旧响应覆盖新选择；加载提示延迟 80ms 显示以减少闪烁。

### 5.4 差异代码高亮

[`diffHighlight.worker.ts`](../src/lib/diffHighlight.worker.ts) 在 Web Worker 中调用 [`diffHighlight.ts`](../src/lib/diffHighlight.ts)，复用 CodeMirror 语言解析器和 Lezer 高亮规则。

1. 按文件扩展名选择解析器，将左右侧分别解析，隔离多行注释等语法状态。
2. 按连续行号分段，缺失的 hunk 上下文会触发解析状态重置。
3. 使用稳定的 `diff-tok-*` 类名生成高亮 HTML，源码内容先转义再输出。
4. 每侧最多处理 500,000 个字符串长度单位，超出预算的剩余内容保持纯文本；未知语言同样使用纯文本。
5. 切换文件时终止旧 Worker；高亮完成前可以先显示普通文本。

已配置的语言包括 Vue、JavaScript / TypeScript（含 JSX / TSX）、JSON、Python、Java、Rust、CSS、HTML、Markdown 和 YAML。部分扩展名复用近似解析器，例如 XML / SVG 使用 HTML、SCSS / Less 使用 CSS。语言名称展示与真正的解析器映射分开维护，显示 TOML、Shell 或 SQL 名称并不表示已有相应语法解析器。

### 5.5 文件树与编辑器

[`fs_ops.rs`](../src-tauri/src/commands/fs_ops.rs) 提供目录枚举、读写文本、路径校验、系统文件管理器定位等能力。文件树展开目录时才加载子项，工具及构建目录、部分点文件以弱化样式展示；文件树的展示规则与搜索的排除规则有所区别。

[`FileEditor.vue`](../src/components/FileEditor.vue) 使用 CodeMirror 6；[`files.ts`](../src/stores/files.ts) 管理标签、原始内容和 dirty 标记。`EditorState` 保存在模块级 Map 中，切换标签时可保留各文件的编辑状态。主题通过 `Compartment` 重新配置，配置及标记类文件通常使用 2 空格缩进，代码文件默认 4 空格。

从变更视图按 `F4` 或点击“编辑文件”可进入对应工作区文件；文件已经打开时直接激活标签，保留未保存内容。关闭文件、关闭仓库等路径通过确认流程处理未保存状态。

文本读取使用 `String::from_utf8_lossy`，检测到二进制则拒绝编辑；保存写出 UTF-8 字节。当前未实现通用编码识别与原编码保留，编辑非 UTF-8 文件时需要留意有损解码后的内容。

### 5.6 内容与文件名搜索

内容搜索由前端 300ms 防抖触发；关键词变化立即使旧请求失效，并通知后端取消，Esc 可清空查询。Rust 使用 `spawn_blocking` 执行实际扫描，借助请求代次和子进程管理取消过期任务。

- Git 根目录优先使用 `git grep -I -n -F --full-name --untracked -z`，进行固定字符串、逐行搜索，默认忽略大小写，并排除常见工具和产物目录。
- 普通目录或 Git 搜索失败时回退为 Rust 目录遍历；遍历中跳过指定噪声目录、二进制文件和超过 1MiB 的文件，并检查取消状态。此大小限制属于遍历后备路径，不能视为 `git grep` 的统一限制。
- 内容结果最多 200 条，单条文本截取约 200 字符，并通过 `truncated` 告知结果上限。
- 文件名查询优先使用 `git ls-files -z -c -o --exclude-standard` 构建索引；普通目录或失败时回退遍历，索引最多 80,000 个路径。
- [`fileNameMatch.ts`](../src/lib/fileNameMatch.ts) 在前端对文件名和路径做包含匹配、多词匹配及条件性模糊匹配，排序后最多展示 100 项。

快捷入口：`Ctrl+P` 查询文件名，`Ctrl+Shift+F` 查询内容。普通目录遍历使用代码内置排除规则，不等价于 Git 的完整忽略规则。

### 5.7 内置终端

[`TerminalPanel.vue`](../src/components/TerminalPanel.vue) 用 xterm.js 显示终端，并通过 addon-fit 适配可用空间。Rust [`terminal.rs`](../src-tauri/src/commands/terminal.rs) 使用 portable-pty 创建 PTY 和 Shell；Windows 默认启动 `powershell.exe -NoLogo`。

- `terminal_create` 返回后端会话 ID，Rust 将 PTY、writer 和 child 放入共享会话表。
- 键盘输入通过 `terminal_write` 写入 PTY；输出在线程中读取，经 `terminal-data` 事件返回。
- 面板尺寸改变时调用 `terminal_resize`，读循环结束发送 `terminal-exit`。
- `terminal_close` 从会话表移除对应资源。
- 前端支持多标签、重命名、排序、固定标签及指定启动目录；固定项按仓库保存在 `localStorage`，恢复的是启动配置，不是旧 Shell 的运行现场。

### 5.8 文件监听与自动刷新

[`watcher.rs`](../src-tauri/src/watcher.rs) 使用 notify 递归监听当前 Git 仓库，忽略访问事件以及 `.git`、`node_modules`、`target`、`dist`、`logs` 等路径和部分临时文件。

后端在连续变更停止 **900ms** 后发出 `repo-changed`；工作区收到当前仓库事件后再做 **250ms** 防抖，仅刷新变更列表，并用排队标记合并刷新期间的新请求。手动完整刷新会重新加载文件树、变更、历史和分支。

由于 `.git` 被忽略，自动刷新不能覆盖所有仅修改 Git 元数据的外部操作；普通目录也没有启动该监听流程。需要重新同步完整状态时可使用界面的刷新按钮。

### 5.9 系统文件交互

[`clipboard.rs`](../src-tauri/src/commands/clipboard.rs) 在 Windows 下直接调用系统剪贴板 API，使用 `CF_HDROP` / Unicode 格式处理文件路径，支持与资源管理器复制、粘贴文件。粘贴操作调用 `fs_ops.rs` 的复制逻辑，对同名目标生成数字后缀，并检查目录复制到自身等情况。

在文件管理器中定位由 Rust 按平台调用对应程序；Windows 文件使用 Explorer 的选择参数，目录则直接打开。

## 6. 数据持久化、日志与权限配置

### 6.1 本地数据

| 数据 | 存放方式 | 行为 |
| --- | --- | --- |
| 最近项目 | Tauri `app_data_dir()` 下的 `recent-projects.json` | JSON 文件，最近打开优先，最多 20 项 |
| 主题、面板布局、差异模式 | WebView `localStorage` | 使用 `gitdiff.*` 键保存偏好 |
| 固定终端配置 | `gitdiff.pinnedTerminals` | 按规范化仓库路径保存名称、目录和顺序 |
| 未保存编辑内容、编辑器状态、差异缓存 | 进程内存 | 当前未持久化为可跨重启恢复的编辑会话 |
| Git 数据与工作文件 | 用户打开的仓库目录 | 由 Git CLI 和文件读写直接操作 |

### 6.2 日志

后端通过 `log` 和 tauri-plugin-log 同时写标准输出与文件，默认等级为 Info。文件日志优先写到可执行文件同级 `logs/gitdiff.log`；目录不可写时回退 `%LOCALAPPDATA%\GitDiff\logs\`，环境变量不可用时使用临时目录下的后备位置。

常规高频 Git 查询主要记录 Debug 日志，写操作使用 Info，失败记录 Warn / Error。前端 `log` Store 是单独的应用操作日志，最多保留 200 条并支持级别筛选；当前没有把所有 Rust 日志实时接入此面板。

### 6.3 边界与配置现状

主窗口配置了 `core:default`、`opener:default`、`dialog:default` 和 `log:default` 插件权限。文件操作在 Rust 侧执行，部分接口会规范化路径并检查目标是否仍位于项目目录中；这些具体校验不能替代对所有自定义命令的完整安全审计。

`tauri.conf.json` 当前将 `csp` 设置为 `null`。应用按本地桌面工具使用，尚未配置自定义 CSP 策略。

## 7. 开发、构建与产物

以下命令用于说明项目现有入口，整理本文时没有执行安装、编译、打包或测试。

### 7.1 环境要求

- Node.js 与 npm：执行现有脚本和前端工具；项目未在 `package.json` 中声明具体 Node 引擎版本。
- Rust / Cargo：编译桌面后端；项目使用 Edition 2021，当前没有固定工具链版本文件。
- Windows 的 Tauri 构建环境，包括 MSVC C++ 工具链、Windows SDK，以及运行时所需的 WebView2。
- Git：需已安装且在 PATH 可用；普通文件夹功能可在 Git 不可用时降级使用。
- Bun：执行现有 `bun:test` 测试时使用；Python：运行图标维护脚本时使用。

### 7.2 常用命令

```powershell
# 安装前端依赖
npm install

# 仅启动 Vite 前端开发服务器
npm run dev

# 启动完整桌面开发环境（会触发 Rust 编译）
npm run tauri:dev

# 前端类型检查并构建资源
npm run build

# 构建桌面程序和 NSIS 安装包
npm run tauri:build

# 构建不带安装包的桌面程序
npm run tauri:portable
```

Vite 端口固定为 `1420`，端口被占用时直接失败，文件监听排除 `src-tauri`。仅运行 Vite 无法提供真实的 Tauri IPC 能力，完整功能应在桌面开发环境中使用。

Tauri 构建前执行 `npm run build`，依次运行 `vue-tsc --noEmit` 与 `vite build`，读取输出目录 `dist/`。打包前执行 `scripts/apply-exe-icon.mjs`，使用 rcedit 给已存在的 Windows 可执行文件写入图标。`Rebuild.ps1` 同样会启动桌面构建。

- 桌面可执行文件：`src-tauri/target/release/gitdiff.exe`。
- NSIS 安装包目录：`src-tauri/target/release/bundle/nsis/`，使用 LZMA 压缩。
- “便携版”命令表示不生成安装包；Git 与 WebView2 等外部运行条件仍需满足。
- 默认窗口为 1280 × 800，最小尺寸为 960 × 600。

## 8. 现有测试与验证范围

前端测试位于 [`tests/diffHighlight.test.ts`](../tests/diffHighlight.test.ts)，使用 Bun，覆盖 Java / Python 高亮、HTML 转义、左右语法状态隔离、hunk 上下文重置、未知及超限内容降级，以及补丁内容前缀解析。

Rust 单元测试分散在源码的 `#[cfg(test)]` 模块中，覆盖状态 / 分支解析、差异参数、内容搜索及取消、Git 搜索和文件索引、部分路径约束、文件复制、剪贴板格式等。`package.json` 当前没有统一的 `test` 或 `lint` 脚本。

```powershell
# 前端现有测试入口
bun test tests/diffHighlight.test.ts

# Rust 测试入口（会编译）
cargo test --manifest-path src-tauri/Cargo.toml
```

本文只进行了源码与配置核对，未执行上述测试，不能据此认定当前分支已通过编译或运行验证。

## 9. 常见维护入口

- 增加 Git 功能：后端 `commands/git_*.rs` → `lib.rs` 注册 → `types.ts` / `tauri.ts` → Store → Vue 组件。
- 修改差异展示：`git_diff.rs`、`sideBySide.ts`、`FileDiffView.vue`；高亮另看 `diffHighlight.ts` 和 Worker。
- 增加语法支持：依赖声明、`languages.ts` 的解析器及名称映射、`cmTheme.ts`，以及相关高亮测试。
- 修改搜索策略：`fs_ops.rs`、`files.ts`、`fileNameMatch.ts` 和 `FileTree.vue`。
- 修改终端行为：`terminal.rs`、`terminals.ts` 和 `TerminalPanel.vue`。
- 修改安装包、窗口或资源流程：`tauri.conf.json`、`vite.config.ts`、`package.json` 和图标脚本。
