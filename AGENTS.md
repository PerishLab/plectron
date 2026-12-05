# Plectron

开始工作前以及交付或关闭 Issue 前，须阅读规范的 [PerishLab 交付治理](https://github.com/PerishLab/.github/blob/main/GOVERNANCE.md)。

## Question

Plectron 是现代应用界面运行时及其工程套件的**可执行架构规范**：如何吸收 Web 模型中经过验证的架构形态，并以足以检验各层边界的最小可运行实现（含真实窗口与脚本驱动交互）来验证这些边界，而非走向通用浏览器兼容或生产级 Electron 替代品。

能力准入的基本单位是**成熟架构形态**，而非标准特性清单：
- 具备稳定数据表示、显式所有权与生命周期、局部失败或缺失语义，以及能削减跨层知识的组合边界。
- 支持增量计算，或能解释多类真实应用场景而不依赖历史兼容行为（如约束到片段、定位字形、不可变场景、逻辑隔离到放置、传输无关请求/响应）。
- Electron、Blink 等引擎仅作语义与设计权衡参考，test262 启发可执行一致性；当标准、成熟引擎与邻近系统收敛，或聚焦实验在本模型确立上述性质时方视为成熟。存疑候选保持隔离在示例或实验中，讨论语义成本前不纳入核心。

## Responsibility

- **单一语义真源**：类型、trait、可执行状态迁移与一致性用例共同定义行为；受影响的契约、实现与用例须同步变更。
- **能力状态区分**：编译通过不代表行为成立，须严格区分缺失（absent）、显式排除（excluded）、支持子集（supported subset）与已验证能力（verified），以可执行能力画像与测试为准，不维护独立散文能力清单。
- **文档与注释边界**：`AGENTS.md` 是仓库唯一维护的非结构化指导文档，仅记录持久意图、架构约束与工作约定，不累积迭代日志、基准结果、已完成清单或临时下一步，也不新增独立架构文档、README 或源码散文规范。
- **唯一源码注释例外**：在 `plumb.toml` 既有 `[ectropy]` 边界内，紧邻已审计原生 FFI 调用或跨线程传递实现（Metal、D3D12、`machine`、`ipcengine`、`observe`、原生平台适配层）的局部 `SAFETY` 说明。采纳上游具体行为时必须保留来源与修订版本。
- **证据与性能纪律**：使用正交应用场景（`apps/*`）评估通用收益与回归，区分热重复工作与新进程启动（新进程不等同冷 OS 或驱动缓存），完整记录负载、配置、资产、构建模式、可执行指纹、样本数与观测端点；布局基准额外记录图形状、阶段耗时、存储驻留与拷贝流量。
- **性能域对比约束**：基准划定所选 UI 运行时性能域，按应用相关性与正交负载维度扩展而非按浏览器特性计数；既有性能域内每一项对比动作相对匹配的 Chromium 参考须保持绝对优势，不以平均值掩盖单项退化，也不按场景身份做特化优化。保留负面与未决结果，原始证据存入独立输出目录，绝不覆盖失败运行或将历史测试重新解读为新验证。
- **工作节奏**：优先推进跨 JS、CSS、排版、渲染、资源或隔离边界的实质性能力批次，避免对最新机制做低回报微调或模糊所有权的强行抽象；开发期跑聚焦检查，交付边界集中执行全量与 GPU 验证；视觉声明须审视真实截图；通过现有控制接口关闭自有进程，不遗留挂起的后台实验。

## Invariants

### 运行时、隔离与生命周期

- **引擎无关组合**：JS Runtime = JS engine + addons（Node 加平台能力为目标现实路线，QuickJS 展示另一选择，toy 不依赖 Node 或 Chromium）。
- **主机注册表与包门面**：Addon 将命名能力发布到单个冻结主机注册表，挂载为 `Symbol` 内置对象的普通 `Symbol.plectron` 键（沿用 `Symbol.iterator` 的引擎自持身份与属性语义，不引入符号注册表、全局对象或字符串键）；`@plectron/engine` 拥有面向应用的命名与组合，应用源码从该包导入能力而非依赖环境全局，测试演练该门面。应用场景在运行时经项目转译器加载，不把 `apps/` 源码内嵌进测试二进制。
- **所有权与逻辑隔离**：运行时构造不分配进程身份，也不裁定能力组合策略。分离控制与渲染运行时后，对象、闭包与原生句柄不可跨越引擎所有权边界，消息仅承载拷贝值或显式资源引用，不共享 JS 堆对象。渲染单元封顶渲染侧权限，控制与渲染仅经公开协议交互；逻辑隔离不强制规定 OS 进程布局。实现状态保持私有，Rust 所有权不得替代其他语言可复现的可观测语义。
- **跨边界可达性与资源回收**：跨运行时调用持有的 JS 值须显式 root；Addon 向 JS 报告自身 roots 与引用边，仅维持对象身份的缓存不构成 root。已连接文档树存活，游离树由可达 JS 包装器或宿主引用维持存活；DOM 监听器随所属节点或显式订阅作用域存活。JS 与 DOM 可用独立 arena，但可达性必须跨边界并回收不可达环；原生资源显式释放，绝不依赖 JS finalizer。

### 几何、布局、滚动与显式隔离

- **数据与身份分层**：边界优先稳定数据表示与显式状态所有权（约束与片段、定位字形、不可变场景、视觉状态、已准备图形资源）；DOM 身份、布局身份与视觉身份严格分离。输入、渲染与资源使用绑定至对应已发布或已确认快照，旧不可变帧必须保留解释自身所需的资源。
- **平台无关几何计算**：`geoengine` 独立于 DOM、图形与平台状态，采用有符号平台无关逻辑单位（设备缩放与像素对齐留给下游），公开请求自持输入以便在调用方与工作线程间无语义变化地迁移；语义操作仅在构成可独立失效、可复用或可观测计算时获得身份。
- **不透明 `Stamp` 与质量身份**：发布态携带不透明 `Stamp`，等价内容跨重算、页拷贝与拓扑槽重映射保持不变，变更内容获新身份；几何质量（`estimated`、`measured`、`stale`）属于发布内容身份（即便数值边界相等），下游复用消费该身份而非生产者对象地址。
- **拓扑、签名与流计算**：`geoengine` 基于状态边界、附件与子 `Stamp` 派生原点无关内容签名（0/1 子项内联，更宽节点局部切片分配），验证父流一致并维护稳定后序，暴露图深度、波宽与扇出；`flex` 分布与块流接收 DOM 规范化后的数值请求并返回摆放、自然尺寸与溢出（DOM 保留 CSS 解释与依赖子项测量）。
- **变更计划与存储策略**：变更计划分离受影响计算与发布连通测量树所需祖先闭包（containment 可止回流但不止发布，测量失效域不等同安全内容身份闭包）。分页几何存储报告逻辑/自有/共享驻留与发布拷贝流量，页宽由消费者基于负载证据选择。
- **附件侧表与复现筛选**：附件仅持稳定身份，负载留在生产方侧表并由 DOM 测量代固定至快照发布；已发布快照独立于缓存驻留保有自有负载侧表，缓存缺失有界注册表负载视作未命中。复现筛选（victim window）按内容寻址、仅限当前测量边界且不计入持久驻留（低于准入上限首击晋升，超上限需二次等值请求才入窗且永不晋升）。DOM `Layout` 持有测量代并弱索引测量节点，投影分支仅持 `Stamp` 与紧凑事实签名，不滞留测量树。
- **显式布局隔离**：要求外部确定宽度、确定高度或 `contain-intrinsic-height: auto <length>` 估算以及绘制裁剪；内在估算参与外层流但不约束受需内容测量。布局管线按 DOM 身份、内容指纹与宽度记忆边界几何（新建 `estimated`，未变记忆壳 `measured`，内容或约束变更保留旧几何为 `stale` 直至视口需求重测）；缓存复用在各隔离壳校验期望质量，失配仅使含该壳的缓存路径失效而不破坏无关兄弟复用；记忆几何共享有界缓存策略，驱逐回退至声明估算且不改变最终实测结果。
- **延迟内部与需求传播**：延迟内部在布局中保持表示且源变更跨越缓存驱逐存活；视觉需求经请求进入内容计算，含已请求但未解析内部的帧禁止提交；聚焦节点及其祖先路径独立于视觉相交持续受需；内容基于不可变布局几何与 Display 实时视觉态推导相关隔离边界，默认含半视口逻辑 overscan。禁止向应用暴露同步 CSSOM 布局度量（如 `scrollTop`、`scrollHeight`、`clientHeight`）。
- **视觉滚动与日志投影**：视觉滚动可独立于内容执行推进。Display 拥有实时滚动偏移并执行内容发布的标签无关控制器策略（单租约写入，用户移动暂停/恢复显式边缘跟随，参考组件与普通元素共用同一公开控制器）。Display 从场景范围投影版本化滚动状态，初始订阅重放、偏移变更与纯范围变更带显式原因进入每空间有序日志，渲染机会合并状态并在内容渲染前异步派发不可变事实给已订阅节点（未观测状态供诊断但不消费内容邮箱）。稳定场景/布局/视口源增量更新偏移，相同刷新不构成投影；视觉专用视口更新仅记录当前视觉态而不重复发布相同内容快照，延迟需求变更则恢复常规发布。
- **锚点重基**：用户移动暂停边缘跟随时，布局替换按 DOM 身份与局部几何保留首个可见直接子项；缺失锚点依次取后继与前驱直接子项并保留各自视口内边距，无语义候选时保留偏移并做常规范围钳制，成功重基以显式锚点原因记入滚动日志。

### 图形执行、呈现与异步动画

- **计算与呈现解耦**：计算执行器选择与物理呈现独立。调度器可重叠执行器初始化与内容构建，并可在显式截止期后将同一不可变已准备作业派发给另一执行器；同一视觉代首个有效结果胜出，迟到作业退休而不重建 DOM、布局或场景。固定回退阈值须有负载证据，执行器完成不代表表面就绪或物理可见。
- **macOS Metal 边界**：计算执行器在单工作线程创建并持有 Metal 设备、队列与可变驻留状态，仅已完成的不可变结果跨向表面；AppKit 视图访问与 `CAMetalLayer` 创建、附着与移除留在主线程；有界邮箱允许在完成回调退休作业前接纳多份提交，禁止在执行器内逐个等待命令缓冲区而串行化准入。
- **Linux X11 CPU/Present 边界**：CPU 参考在 X11 事件循环外的单计算工作线程光栅化：`draw` 返回 pending，每窗至多保留一个光栅作业；针对过时设备输出的结果退休并按最新输出重交，生产前被取代报告失败回执。事件循环线程将成品上传至窗深 pixmap（`ShmPutImage`，无 MIT-SHM 退回 `PutImage`），按每窗序号以 `PresentPixmap` 交给服务器并在服务器接受后记录 `produced` 经 `completed()` 报告；无 Present 扩展或 `PresentPixmap` 失败则直拷窗口且不报告可见性。`visible()` 仅在窗口已映射且 `PresentCompleteNotify`（pixmap 类）携带可用宿主单调 `ust` 时报告；被跳过、不可用 `ust` 或未映射均不报告且不重试（真实显示器为物理呈现，Xvfb 为模拟 vblank）。
- **异步渲染与动画**：按依赖顺序演进（新进程/内容/场景/提交/呈现观测 -> 不可变动画计划、目标代、取消与效果发布 -> 邮箱隔离采样 -> 合并、背压与可见策略 -> 基于 CPU/内存证据调优）。DOM 与 CSSOM 拥有动画声明并编译计划；动画执行器仅拥有时间采样，不持有文档、布局或可变场景；Render 应用视觉效果，呈现提供节奏观测。替换、暂停、取消等控制转换有序可靠，同目标代采样可合并至最新值，过时代丢弃且不复活退休视觉态。仅在证明不影响样式、布局或绘制重建后，方可准入新的独立采样属性。启动优化须保留可分别观测的语义激活、首场景、首提交与首次成功呈现里程碑。

### 模板、组件与响应式边界

- **`pt` 模板契约**：`pt` 在资源边界将纯模板 `.pt` 转译为 JS；每个模板函数接收 document，由内置标签构造游离 DOM 子树并返回 host 与 refs，不执行挂载、组件调用或销毁。忽略标签间纯排版空白，保留非空文本节点；字面属性编译为显式 DOM 属性写入；命名 `@event={handler}` 编译为模板结果上的可选 `listen(handlers, scope)`，由 JS 显式调用并持有作用域。独立 JS 模块拥有组件构造、组合、行为、事件作用域、挂载与销毁，`main.ts` 显式挂载根，加载模块无挂载副作用；组件层对 DOM 引擎语义无权限。
- **边界组件**：JS 边界组件接收专用 host 并组合响应式所有权与组件实例：游离构造替换内容、单次提交子项替换并销毁旧实例；显式失败工厂接收错误与 reset 闭包，无工厂或工厂失败时发布固定惰性终端节点（不运行应用回调）；视觉恢复与诊断报告独立。
- **`@plectron/reactive` 与错误边界**：`@plectron/reactive` 在 JS 侧拥有作用域化 Proxy 依赖与副作用生命周期，`Scope` 仅通过 `new Scope()` 构造（无并行工厂），须显式销毁而不依赖 finalizer。响应式错误边界由 JS 显式拥有：处理失败后退休所属响应式子树、继续无关调度任务并在显式销毁前可重置（仅失败后可重置，按新代重建 setup，陈旧回调惰性，已退休父代不可经旧 reset 复活）；内容失败与处理器失败产出独立诊断记录并保留双错误，处理器失败上移至最近父边界，无边界则进入运行时作业拒绝通道。setup 提供的回调包装器在注册时捕获所有者、同步调用期间无依赖追踪地恢复所有权并观测返回 Promise 拒绝，所有权不跨越 `await`，已销毁包装器惰性，其待决 Promise 后续失败进入运行时拒绝通道。

### 平台节奏、文本组合与输入契约

- **事件循环与通知**：应用事件循环合并内容节奏为空闲、连续或单调截止期，截止期所有权留在事件循环而非动画执行器定时器；原生呈现源按需提供脉冲、无需求休眠。跨线程生产者通过平台无关通知能力映射至原生事件源，通知在发布成功后发出且可合并，消费者按工作上限排空队列（不将唤醒视为消息计数），维持消息/错误交付屏障并在残留工作时重装就绪；内容结果发布、Metal 命令完成、呈现结果发布与 IPC 准入共用同一原生事件源。
- **跨平台连续脉冲**：脉冲时间戳单调不减，表示该帧期望呈现时间（`requestAnimationFrame` 语义对应物）：macOS 取 display link `targetTimestamp`；Linux 取每窗 xid 上 X11 Present `NotifyMSC` 完成的 `ust` 加实测周期预测（无周期或无效 `ust` 回退至完成观测时间，无扩展回退 16 ms 定时器）；Windows 用 16 ms 定时器；Xvfb 模拟 vblank 不构成物理刷新证据。
- **文本组合（IME / Compose）**：跨平台统一为单 `Composition` id 契约：首 `Mark`=`compositionstart`，每次 `Mark`=`compositionupdate`（携带完整 preedit 与选区），`Commit`=带插入文本的 `compositionend`，`Cancel`=空文本 `compositionend`。开启会话的按键先作键盘输入上报，已开会话消耗的键不产生键盘输入（无 keydown 229 或 `isComposing` 流），无需会话的文本按普通文本输入到达；`Input::focus` 切换字段取消而非提交会话，过时 id 忽略。macOS 映射 `NSTextInputClient`；Linux 通过核心 `GetKeyboardMapping` 解码 keysym 喂给运行时加载的 `libxkbcommon.so.0` 与系统 X11 Compose 表（无需开发包，缺失时直通未组合；拒识序列、失焦、键图变更或 Ctrl/Alt 组合键取消会话）；Linux XIM/IBus 预编辑与 Windows TSF 暂缓。
- **滚轮契约**：滚轮 `delta` 为垂直 CSS 像素（正值向下，即 `DOM_DELTA_PIXEL`），行步长统一 `platform::shared::LINE = 120 px`（对齐 Chromium X11 `kWheelScrollAmount` `chromium/src e582cad` 与 Windows `WHEEL_DELTA`；macOS 精确滚动取点为像素、行滚动乘 `LINE` 并结转亚像素余数）；共享滚轮为垂直专用期间不派发水平滚轮与 XI2 平滑滚动。
- **指针与隐式捕获**：指针 `Point` 为相对窗口内容原点的有符号 CSS 像素；主键按下隐式捕获指针，释放前 `Move`/`Up` 持续携带含窗外/负值的真实坐标，`Cancel` 仅表示原生捕获或焦点真实丢失且后无 `Up`；内容命中测试将窗外视作无目标，窗外 `Up` 结束按压但不激活。离窗上报无位置 `Move`（`pointerleave`），捕获期间跨越事件滞留至 `Up`/`Cancel` 后触发（Linux 经 X11 隐式抓取并忽略 `NotifyInferior`，Windows 经 `SetCapture` + `TrackMouseEvent(TME_LEAVE)`，macOS 经视图 tracking area 与 AppKit 拖拽派发）。

### 现代语言、缓存策略与观测契约

- **语言与文本**：拒绝 `var`、sloppy mode、隐式全局赋值与 `with`；文本采用 Unicode 标量语义而非 UTF-16 码元索引（不静默引入代理对兼容），跨边界文本转换显式且可失败；语法拒绝先于副作用，普通语言异常与宿主/预算故障分离；类支持构建于通用对象/构造模型之上，不因简化类表层而排除普通构造器。
- **缓存、配置与计数器**：缓存是可丢弃加速态，未命中与驱逐必须保持语义；缺失变更历史须重建而非返回空变更集；整数槽位不证明内容可复用；资源身份区别于 URL、放置与设备驻留；缓存记账非进程 RSS。可调策略数提升为命名消费者默认值并按需经 `config` 覆盖，语义常量与策略分离，不静默钳制故意非法配置或掩盖消费者拒绝。内容计算计数器在内容实例生命期内累积成功布局与绘制次数，按同实例快照差值度量动作并与末次引擎报告区分（空操作检查点不得抹除动作内先前需求工作）。
- **时间端点与呈现重试**：帧与任务记录的 `admitted`、`produced`、`visible`、`detected`、`seen`、`replied` 均为发布存储纪元起的宿主单调纳秒：`produced` 为生产侧结果构建完成（帧生产含 drawable 获取与呈现拷贝，非硬件 GPU 耗时），`visible` 为可选物理呈现证据（无呈现时间戳的 drawable 回调即丢帧；调度器仅保留同一不可变完成帧重试表面呈现直至可见或截止期届满，不重算 DOM/布局/场景且不阻塞内容完成或逻辑交互），`detected` 标志所有者发布与逻辑输入就绪，`replied` 为响应构造而非 socket 交付。各阶段可能重叠，禁止相加或以阶段中位数拼凑样本；启动测试须读取保留的首帧记录。
- **查询、追踪与容差**：查询服务仅持只读能力，普通读取永不推进执行，任务与帧完成为独立记录，超时仅过期等待而不取消任务，关闭查询服务不取消执行，关闭执行所有者取消其待决记录。跨线程观测信封显式传递上下文（不继承接收方环境上下文，不追溯已运行任务）；`parent` 记录因果，`enclosing` 记录同线程同会话执行嵌套，自耗时仅减执行子项；多源合并回调未建模多因归因前保持未归因。正确性与生命周期契约为硬校验，工作计数与耗时为观测项；CPU/Metal 通道差异按既有渲染器容差报告，不要求位相等也不静默放宽校验。

## Non-goals

- 不追求生产级 Electron 替代品或通用浏览器兼容；既有代码无兼容特权，偶然 toy 行为不得静默成为规范；现有省略不自动构成路线图承诺，严禁改写上游夹具以掩盖不支持或显式排除的语义。
- 排除 `document.write` 与解析流注入、`float`/`clear`（图文环绕另作独立候选）、导航与环境 BOM API、表单语义（`Input` 仅为聚焦单行编辑器，提交缓冲与瞬态 IME 组合分离，原生适配层在边界转换文本索引）。
- 代表性应用场景省略视频、SVG、Canvas、WebGL 等独立复杂模型；引入新语义模型须先讨论。
- 本仓库实现不是安全沙箱：实现预算不意味着生产级隔离或可靠性，Plumb Guard 治理证明也不是不可信构建脚本的沙箱。
- 200,000 维护行参考是可修订标尺而非硬上限或交付目标（统计含实现、DSL、测试、测试架与示例，未改动的上游夹具与依赖附来源单独报告）；禁止在夹具目录隐藏实现或压缩代码操纵度量。
- 不以不透明图形框架替代原生 GPU 学习面；不保留空壳推测性音频接口（音频端口随首个具体音频模型引入）；其他平台模块仅随首个具体实现添加。

## Authorities

依赖方向始终从应用组合指向引擎，绝不反向；各层保留独立权限而不相互复制：

- `crates/jsengine`、`crates/jsruntime`、`crates/machine`：语言执行、addon 组合运行时与底层可执行内存/ABI。
- `crates/domengine`：文档状态、CSSOM 与几何/绘制事实捕获。
- `crates/geoengine`：平台无关几何身份、闭合拓扑事实、变更计划、不可变代与几何计算。
- `crates/textengine`：独立于 DOM、图形 API 与平台字体句柄的字体资源、塑形与设计坐标轮廓。
- `crates/graphics`：`graphics::shared`（不可变场景、视觉快照、准备/提交契约与 CPU 参考）、`graphics::metal` 与 `graphics::d3d12`（原生 GPU 边界与可绘制层配置）。
- `crates/platform`：`platform::shared`（原生无关窗口身份、设备输入、焦点与显示端口协议，泛型错误留给应用组合定型）及原生窗口/文本输入/表面适配（`macos`、`linux`、`windows`）。
- `crates/webengine`：单 URL 绑定内容实例及其渲染运行时组合。
- `crates/ipcengine`：通信协议、通道生命周期与传输适配（控制消息、文件/资源交付与原生共享通道各自保持独立契约）。
- `crates/config`：不透明值分发；消费方决定消费、解释或拒绝，存储成功非消费确认，无具体需求不加集中校验/回滚。
- `crates/shared`、`crates/grammar`：引擎无关契约/资源与消除词法/语法重复的匹配 DSL（不替代语义解析或手写复杂后端）。
- `crates/observe`：诊断会话、关联区间、时钟观测与原生剖析适配；记录永不拥有执行或资源生命周期，关闭时透明，丢数与不完整显式。
- `crates/pipeline`：静态类型节点组合与执行观测；保留引擎节点算法、准入策略与结果所有权，透明节点直调既有工作，重复子图各拥独立观测域，提交与完成轮询分离。
- `crates/pt`、`crates/project`、`crates/typescript`：`.pt` 纯模板转译、项目资源翻译边界与 TypeScript 支持。
- `crates/lib`、`crates/cli`、`crates/shell`：应用控制、平台资源与内容组合；CLI 作为对标 Cargo 的工程控制面编排稳定契约而不拥有引擎语义（先由探索工具沉淀稳定模型再提升进 CLI）；输入、显示与诊断输出保持独立端口。
- `packages/engine`（`@plectron/engine`）、`packages/reactive`（`@plectron/reactive`）、`packages/composition`：面向应用的宿主能力门面、响应式作用域与组合边界。
- `apps/*`：正交可执行应用场景及资源目录。
- `tools/*`：`tools/check`（产品自有受影响验证规划器）、`tools/spec`（场景/基准/追踪/布局归因/字体与塑形神谕）、`tools/observe` 与 `tools/observation`（采样、handoff、IPC、帧回执、被动查询与手感诊断）、`tools/chromium`（独立对比观察，无兼容约束）、`tools/serve`（回环 HTTP 服务）、`tools/fixtures`（上游夹具）。
- **仓库治理与静态检查**：`plumb.toml` 声明仓库 seat、proof lanes 与 `[ectropy]` 边界/语法授权；Plectron 消费 Plumb Rust 基底提供命令面而不把引擎语义移入治理。Ectropy 是独立开发工具而非 Cargo 依赖，扫描范围与命名策略继承 Plumb Depot 默认值叠加 `plumb.toml` 配置，以修复发现替代宽泛豁免，善用命名空间上下文保持简洁单词命名。保持依赖精简并提交 `Cargo.lock`。

## Verification

常规验证保持原生进程无窗，通过离屏设备或未附着层演练 Metal，并以确定性虚拟输入源覆盖同一路径；原生窗口仅用于附着与呈现变更，物理焦点仅用于 AppKit 事件/文本输入桥变更或跨边界诊断。原生窗口操作须停留在所属线程。

test profile 默认对 `graphics` 启用 `opt-level=1` 并保留 debug assertions 与溢出检查；排查未优化图形时运行 `cargo test --workspace --config profile.test.package.graphics.opt-level=0`。

### 核心检查与交付门禁

```sh
cargo fmt --all -- --check
ectropy .
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo conformance
cargo spec matrix
cargo spec budget
cargo spec scenarios
```

在每个检出中使用 `plumb configuration install .` 投影暂存快照钩子。Plumb Guard 在隔离的 Git 索引快照上运行，`tools/check` 将暂存变更转为可解释的受影响验证计划（格式化、ectropy、变更 crate Clippy、直接消费者检查与能力测试；未知可执行变更或工作区基础设施变更升级为全量）。`cargo verify plan --staged` 预览计划，`cargo verify run --full --staged` 显式运行全量。钩子绝不自动格式化或暂存，Guard 运行期间禁止编辑或暂存文件，未暂存文件不得掩盖暂存缺陷。Guard 期间由 Plumb 拥有构建设置，禁止向提交注入 Cargo profile 或增量环境变量；需要原生图形诊断时在显式验证命令上启用后再经投影钩子提交：

```sh
MTL_DEBUG_LAYER=1 MTL_SHADER_VALIDATION=1 cargo verify run --full --staged
git commit
```

### 应用、场景与诊断入口

- **本地应用与控制**：`cargo model dev start apps/counter` 启动配置好的原生交互应用，`cargo model ctl` 提供本地进程检查与控制，`cargo serve` 通过回环 HTTP 提供示例资源。
- **查询与观测控制**：`cargo model ctl PID query '{"type":"latest","unit":1}'` / `read` / `wait` 查询帧与异步任务记录；`cargo model ctl PID observe '{"type":"start","options":{}}'`（及 `status`/`stop`/`discard`）与 `cargo model observe PID SESSION OUTPUT.json` 控制并导出观测会话（已停会话不再接纳新区间，`discard` 要求已停且零未闭区间，`start` 不覆盖既有证据）。
- **场景与布局诊断**：`cargo spec scenario|summarize|compare|layout-compare|layout-cause|experiment` 提供可复现场景检查与因果诊断（计划位于 `tools/spec/resources/experiments/`；`layout-cause` 以几何身份、内容指纹与请求指纹关联缓存准入与重算，默认按请求变体、未命中原因与复现分组）。
- **测量与外部神谕**：`cargo spec trace PLAN --output DIRECTORY --options JSON` 产出有界便携区间报告；`cargo spec dispatch-measure`、`cargo spec stream-measure`、`cargo spec startup-measure`（原生应用加 `--application PATH --native-window`）分别测量调度策略、流式通道与新进程启动；`cargo spec font-assets` 与 `cargo spec shape-oracle` 在证据清单中保留上游来源、修订、可执行版本与内容摘要；Chromium 对比经 `cargo chromium measure`。
- **深度观测**：`cargo observe record PLAN --output DIRECTORY` 与 `report FILE --output DIRECTORY` 关联 macOS CPU Counters；`cargo observe bench` 轮换 disabled/wall/thread-CPU/native 报告动作级扰动（带插桩耗时非无插桩基准）；`cargo observe handoff`（配合 `PLECTRON_EXPERIMENT_OUTPUT` 与 `cargo test -p plectron-observe --release --test handoff experiment -- --ignored`）、`cargo observe ipc`、`cargo observe frames`（`--interval 5` 测试查询频率影响）、`cargo observe passive` 与 `cargo observe feel`（macOS 真窗手势诊断，`--drive forward|reversal` 标定 Display 路径，仅当 `assessment.valid` 为真时解读，视作诊断证据而非跨引擎基准）。

## Exit

- 受影响的契约、实现、测试与一致性用例同步更新并通过对应验证（交付边界通过全量校验且无新增回归）；已完成的更改在所需检查通过后默认提交到本地，保持提交连贯并报告提交哈希，发布与推送为独立动作。
- 若本仓库或治理配置变动，运行 `plumb affirm --write` 同步 `.plumb/affirmed.toml`，并确认 `plumb doctor .` 无 `document.charter-skeleton`、`document.unstructured-whitelist`、`document.bailiwick-indexed` 或 `structure.seat-affirmed` 等问题。
- 所有提交通过 Plumb 投影钩子完成并携带 `Plumb-Guard-Proof` trailer，工作树无残留未跟踪文件；所有由验证、观测或 Chromium 对比启动的自有进程与浏览器会话均已关闭。
