### MP4 Split N Join 简体中文。每条消息的名称与 en.ftl 相同；缺少或有错误的消息显示为英文。

language-name = 中文（简体）

## 列表

list-and = { $rest }和{ $last }
list-comma = 、
format-comma = ，
full-stop = { $text }。{ $next }
next-sentence = { $text }{ $next }

## 快捷键

key-space = 空格键
key-left-right = 左方向键、右方向键
key-shift-left = Shift+左方向键
key-shift-right = Shift+右方向键
key-shift-left-right = Shift+左方向键、Shift+右方向键
key-up-down = 上方向键、下方向键
key-alt-left-right = Alt+左方向键、Alt+右方向键
key-delete = Delete
key-del = Del
key-ctrl-tab = Ctrl+Tab、Ctrl+Shift+Tab
key-ctrl-w = Ctrl+W
key-esc = Esc
key-ctrl-o = Ctrl+O
key-alt-x = Alt+X
key-wheel = 鼠标滚轮

## 工具栏

toolbar-more = 更多：主题、语言、设置、会话、更新、快捷键、关于
toolbar-more-tip = 主题、语言、会话、更新、快捷键、关于
toolbar-open = 打开…
toolbar-open-name = 打开录像（Ctrl+O）
    .touch = 打开录像
toolbar-open-tip = Ctrl+O，或把文件拖到窗口上
export-cancel = 取消
export-cancel-name = 取消导出（Esc）
    .touch = 取消导出
export-parts = { $count ->
    [0] 导出
   *[other] 导出 { $count } 个片段
}
export-split-tip = 把保留的片段写入 { $folder }
export-tip-open = 请先打开录像
export-tip-busy = 正在导出
export-tip-keep = 拆分录像并至少保留一个片段
export-tip-add = 请先将片段加入合并列表
export-tip-mismatch = 有一个片段与其他片段不匹配；请先移除它
export-join = 导出合并后的视频
export-join-tip = 把合并后的视频写入 { $file }
progress-part = 正在写入第 { $index } 个片段，共 { $count } 个
progress-join = 正在写入合并后的视频
progress-elapsed = { $percent } % · 已用 { $time }
progress-name = { $label }，{ $percent }%

## 标签页

tab-close-name = 关闭 V{ $number }（Ctrl+W）
    .touch = 关闭 V{ $number }
tab-close-tip = 关闭（Ctrl+W）
tab-error = 无法显示画面：{ $error }
tabs-scroll = 滚动标签页
decoding-gpu = 用显卡解码
decoding-cpu = 用软件解码
video-short = { $height }p · { $rate } fps · { $length }
video-facts = { $width } × { $height } · { $rate } fps · { $length } · { $size }

## 更多菜单（⋯）

menu-theme = 主题
menu-follow-windows = 跟随 Windows
menu-follow-system = 跟随系统
theme-light = 浅色
theme-dark = 深色
menu-language = 语言
menu-language-open = 语言…
menu-language-windows = Windows 显示语言
menu-language-system = 系统语言
menu-remember = 记住设置
menu-remember-tip = 把主题、语言、文件夹、最近的录像、窗口位置和会话（打开的视频及其拆分点，以及合并列表）保存在程序旁边的 mp4splitnjoin.json 中。关闭此项会删除该文件。
menu-remember-failed = 无法记住设置
menu-export-session = 导出会话…
menu-import-session = 导入会话…
menu-updates = 检查更新
menu-keys = 快捷键
menu-about = 关于

## 对话框

dialog-ok = 确定
dialog-yes = 是
dialog-no = 否
keys-title = 快捷键
keys-play = 播放或暂停（也可以点击画面）
    .touch = 播放或暂停
keys-frame = 后退或前进一帧（按关键帧剪切时为一个关键帧）
keys-second = 后退或前进一秒
keys-wheel = 在画面或其下方的按钮上：播放头后退或前进，滚轮每滚动一格，移动细节条长度的十分之一
keys-jump = 上一个或下一个拆分点，合并模式中为拼接点（没有时为开头或结尾）
keys-split = 在当前帧拆分
keys-keep = 保留或跳过播放头所在的片段
keys-mode = 进入合并模式，或返回拆分模式
keys-move = 合并模式：把播放头所在的片段前移或后移一位
keys-remove = 合并模式：将播放头所在片段移出合并列表
keys-videos = 下一个或上一个视频
keys-close = 关闭当前视频
keys-cancel = 取消导出，或放回正在拖动的片段
keys-open = 打开录像（也可以拖到窗口上）
keys-quit = 退出
about-summary = 把 MP4 录像拆分成片段，并合并其中的片段，无需重新编码。
about-story = 这个项目的灵感来自 Alex Thuering 开发的 MP4Tools 中的 MP4Splitter。多年来，我经常用他的应用剪辑 OBS 和 XSplit 录制的 MP4 录像，把游戏过程快速剪成片段，方便和一起玩游戏的朋友们分享。当时 MP4split 的独特之处在于完全不转码，所以导出的片段能完整保留原有的音画质量。但是在我看来，Split 和 Join 本应是一个应用，却是两个分开的应用；选帧很不顺手，进度条卡顿得厉害，界面也需要大改。于是就有了这个项目，MP4 Split N Join。基于研究的界面设计、快得多的响应速度、在一个应用中对多个视频进行拆分和合并，还有我最喜欢的一点：不转码。
about-source = 源代码：
about-support = 支持本项目：
about-built = MP4 读写、解码和计时：FilmCraft 和 craft-libs。
about-fonts = 文字：Atkinson Hyperlegible Next，以及 Noto Sans Arabic、Noto Sans Devanagari 和 Noto Sans SC；时间：Cascadia Mono。
about-decoding = 视频解码：{ $how }。
decoding-hardware = 硬件（{ $name }），不可用时用软件
decoding-software = 软件（{ $reason }）
about-licence = 许可证：GNU Affero General Public License，仅限第 3 版。
about-warranty = 本软件不提供任何担保。你可以按照此许可证分享和修改它，许可证全文见“许可证和声明”。
about-notices = 许可证和声明…
licences-title = 许可证和声明
licences-intro = MP4 Split N Join 采用 GNU Affero General Public License（仅限第 3 版）许可，其全文列在下方最前面。它由其后列出的软件和字体构建而成，各自遵循其许可证。
agents-failed = 智能体无法连接到此窗口

## 打开、关闭和导出

open-title = 打开录像
open-filter = MP4 录像
open-all = 所有文件
open-failed = 无法打开录像
title-joined = 合并后的视频 - { $product }
close-title = 关闭视频？
close-text = V{ $number } 有 { $count } 个片段在合并列表中。关闭该视频并从列表中移除它的片段吗？
replace-title = 替换文件？
replace-where = { $folder } 中已有以下文件：
replace-ask = 替换吗？
export-done = 已把 { $count } 个文件写入 { $folder }，用时 { $seconds } 秒。没有重新编码任何内容。
export-cancelled = 已取消导出。未完成的文件已删除。
export-failed = 导出失败：{ $error }

## 会话

session-export-title = 导出会话
session-import-title = 导入会话
session-filter = 会话文件
session-file = { $name } 会话
session-replace = 导入此会话会关闭已打开的视频，并替换合并列表。要导入吗？
session-export-failed = 无法导出会话
session-import-failed = 无法导入会话
session-incomplete = 会话中有部分内容未能打开
session-not-found = { $name }：既不在会话记录的位置，也不在会话文件旁边。
session-changed = { $name }：保存会话后已被更改，或已无法打开。
session-join-left-out = 合并列表中有 { $count } 个片段随其视频一起被略去。
session-not-session = 此文件不是 MP4 Split N Join 会话。
session-newer = 此会话由更新版本的 MP4 Split N Join 保存。请先更新程序再打开它。
session-unreadable = 无法读取此会话文件：{ $reason }

## 检查更新

updates-title = 检查更新
updates-checking = 正在向 GitHub 查询最新版本…
updates-latest = { $version } 是最新版本。
updates-newer = 版本 { $version } 已发布；当前版本是 { $current }。请从它的发布页面下载：
updates-open = MP4 Split N Join { $version }
updates-none = GitHub 上还没有发布任何版本。
updates-failed = 无法查询 GitHub：{ $reason }。所有版本都在发布页面上：
updates-releases = 发布页面

## 大小和时间

size-gb = { $size } GB
size-mb = { $size } MB
size-kb = { $size } KB
ago-now = 刚刚
ago-minutes = { $count } 分钟前
ago-hours = { $count } 小时前
ago-yesterday = 昨天
ago-days = { $count } 天前

## 空窗口、画面和右栏

drop-title = 把录像拖到这里
drop-formats = MP4、MOV 或 M4V。片段是复制出来的，从不重新编码。
drop-open = 打开录像…
picture-name = 视频画面。点击播放或暂停。
    .touch = 视频画面。播放或暂停。
picture-join-name = 合并后的视频画面。点击播放或暂停。
    .touch = 合并后的视频画面。播放或暂停。
picture-tag = { $name } 中的 { $time }
join-add-hint = 从右侧的合并片段中添加片段
status-folder = 在文件夹中显示
status-play-join = 播放该文件
status-play-split = 播放第一个文件
save-to = 保存到
save-change = 更改…
save-change-tip = 选择写入文件的文件夹
save-change-name = 更改“保存到”文件夹
recent-title = 最近的录像
recent-empty = 你打开的录像会显示在这里。
recent-open = 打开 { $name }
recent-missing = 原位置找不到该文件
recent-opened = { $length } · { $size } · { $ago }打开
column-width-name = 右栏宽度
column-width-value = { $percent }%

## 播放和移动播放头

play-pause = 暂停（空格键）
    .touch = 暂停
play-play = 播放（空格键）
    .touch = 播放
second-back = −1 秒
second-back-name = 后退一秒（Shift+左方向键）
    .touch = 后退一秒
second-forward = +1 秒
second-forward-name = 前进一秒（Shift+右方向键）
    .touch = 前进一秒
step-back = 上一帧（左方向键）
    .touch = 上一帧
step-forward = 下一帧（右方向键）
    .touch = 下一帧
step-back-keyframe = 上一个关键帧（左方向键）
    .touch = 上一个关键帧
step-forward-keyframe = 下一个关键帧（右方向键）
    .touch = 下一个关键帧
step-back-seams = 上一帧，可跨过拼接点（左方向键）
    .touch = 上一帧，可跨过拼接点
jump-split-back = 上一个拆分点（上方向键）
    .touch = 上一个拆分点
jump-split-back-tip = 上一个拆分点，或开头（上方向键）
jump-split-next = 下一个拆分点（下方向键）
    .touch = 下一个拆分点
jump-split-next-tip = 下一个拆分点，或结尾（下方向键）
jump-seam-back = 上一个拼接点（上方向键）
    .touch = 上一个拼接点
jump-seam-back-tip = 上一个拼接点，或开头（上方向键）
jump-seam-next = 下一个拼接点（下方向键）
    .touch = 下一个拼接点
jump-seam-next-tip = 下一个拼接点，或结尾（下方向键）
time-tip = 输入时间并按 Enter
time-name = 位置
time-join-tip = 输入合并后视频中的时间并按 Enter
time-join-name = 合并后视频中的位置
time-of = 共 { $total }
time-frame = 第 { $frame } 帧

## 时间轴下方的细节条

span-whole-recording = 整个录像
span-whole-join = 整个合并后的视频
span-seconds = 播放头附近共 { $count } 秒
span-minutes = 播放头附近共 { $count } 分钟
span-hours = 播放头附近共 { $count } 小时
legend-playhead = 播放头
legend-keyframe = 关键帧
legend-split = 拆分点
legend-seam = 拼接点
detail-name = { $span }：点击或拖动以移动播放头；鼠标滚轮显示更多或更少
    .touch = { $span }
detail-join = 合并后的视频：{ $span }
mark-split = 拆分 { $time }
mark-seam = 拼接点 { $time }

## 拆分模式

cut-at = 剪切位置
cut-exact = 精确帧
cut-keyframe = 关键帧
split-here = 在此拆分
split-here-name = 在此拆分（S）
    .touch = 在此拆分
split-here-tip = 在当前帧拆分（S）
split-title = 拆分片段
split-count = { $parts } 个片段 · { $points } 个拆分点
split-none = 还没有拆分点
split-keeping = 保留 { $kept } 个 · { $length } · 约 { $size }
split-help = 转到某一帧并按“在此拆分”（S）。每次拆分都会增加一个片段；为每个片段选择保留或跳过。
    .touch = 转到某一帧并按“在此拆分”。每次拆分都会增加一个片段；为每个片段选择保留或跳过。
split-chooser-name = V{ $number } 的拆分片段；选择其他视频
chooser-none = 没有拆分点
chooser-parts = { $parts } 个片段，保留 { $kept } 个
part-skipped = 已跳过
part-written = 已写入
part-writing = 正在写入 { $percent } %
part-waiting = 等待中
part-tag = 片段 { $n }
part-name = 片段 { $n }，{ $span }：转到其开头
time-span = { $from } 至 { $to }
part-keep-name = 保留片段 { $n }（按 K 切换播放头所在片段的保留状态）
    .touch = 保留片段 { $n }
part-kept-name = 片段 { $n }，已保留
part-skipped-name = 片段 { $n }，已跳过
keep = 保留
skip = 跳过
parts-remove-after = 移除此片段之后的拆分点
parts-remove-before = 移除此片段之前的拆分点
parts-remove-all = 移除所有拆分点
exists-lead = 已有 { $count } 个文件：
exists-more = { $first }、{ $second }，另有 { $more } 个文件
exists-ask = 导出前会先询问是否替换。
timeline-whole = 整个录像，V{ $number }
timeline-drag = 拖动以移动播放头
timeline-parts-drag = { $parts } 个片段 · 拖动以移动播放头
timeline-view = { $span }：下方细节条显示的范围
timeline-frames = { $length } · { $frames } 帧
timeline-here = { $time } · 第 { $frame } 帧
timeline-value = { $time }，第 { $frame } 帧
name-value = { $what }：{ $value }
timeline-position = 录像中的位置

## 合并模式

join-title = 合并片段
join-count = 来自 { $videos } 个视频的 { $parts } 个片段
join-bar-empty = 还没有内容：打开它，添加已打开视频的片段
join-bar-name = 合并片段：打开合并模式（J）
    .touch = 合并片段：打开合并模式
split-bar-name = 拆分片段：返回 V{ $number } 的拆分模式（J）
    .touch = 拆分片段：返回 V{ $number } 的拆分模式
join-nothing = 还没有添加任何内容
join-summary = { $length } · 约 { $size }
join-in-order = 合并列表（按顺序）
join-empty-help = 还没有内容。点击“添加片段”下的按钮，可将对应片段添加到合并列表末尾。
join-add-parts = 添加片段
join-retimed = { $rate } fps：{ $speed } 倍速，无声
join-mismatch-note = { $why }合并这个片段需要重新编码。请先移除它，再导出。
join-one = 目前有一个片段：{ $format }。你添加的片段必须与它匹配，才能无需重新编码地合并。
join-match = { $count ->
    [2] 两个片段匹配：{ $format }。无需重新编码即可合并。
   *[other] 全部 { $count } 个片段匹配：{ $format }。无需重新编码即可合并。
}
join-rate-title = 合并后视频的帧率
rate-lowest = 最低，{ $rate }
rate-highest = 最高，{ $rate }
rate-custom = 自定义…
rate-custom-name = 自定义帧率，每秒帧数
unit-fps = fps
join-retime-lead = { $count ->
    [2] 两个片段无需重新编码即可合并：{ $format }。
   *[other] 全部 { $count } 个片段无需重新编码即可合并：{ $format }。
}
join-retime-group = { $list } 的录制帧率为 { $rate } fps。按 { $target } 播放时会保留每一帧，播放速度为 { $speed } 倍，不保留原声。
tape-word = 注意
tape-hide = 隐藏此提示
tape-rates = { $which ->
    [lowest] 检测到视频帧率不同，将使用最低帧率：{ $rate } fps
    [highest] 检测到视频帧率不同，将使用最高帧率：{ $rate } fps
   *[custom] 检测到视频帧率不同，将使用自定义帧率：{ $rate } fps
}
tape-rates-action = 选择帧率
tape-mismatch = { $list } 与其他片段不匹配：移除后才能导出
tape-show = 在合并片段中显示 { $name }
join-row-name = { $label }，{ $length }：转到它在合并后视频中的位置
join-row-facts = { $width } × { $height } · { $rate } fps
join-row-remove-name = 将 { $label } 移出合并列表
join-row-remove-tip = 移出合并列表（按 Delete 移除播放头所在的片段）
join-menu-remove = 移出合并列表
join-menu-remove-before = 移除此片段之前的所有片段
join-menu-remove-after = 移除此片段之后的所有片段
join-menu-remove-all = 移除合并列表中的所有片段
add-name = 添加 { $label }，{ $length }
add-name-skipped = 添加 { $label }，{ $length }，已在拆分片段中跳过
add-name-used = 添加 { $label }，{ $length }，已在合并列表中
add-skipped-tip = { $label } 已在拆分片段中跳过：在那里选择保留即可添加
join-earlier-name = 把 { $label } 前移（Alt+左方向键）
    .touch = 把 { $label } 前移
join-later-name = 把 { $label } 后移（Alt+右方向键）
    .touch = 把 { $label } 后移
join-earlier-tip = 前移一位（Alt+左方向键）
join-later-tip = 后移一位（Alt+右方向键）
join-selected = 已选择
join-remove = 移除
join-remove-name = 将 { $label } 移出合并列表（Delete）
    .touch = 将 { $label } 移出合并列表
join-remove-tip = 将播放头所在的片段移出合并列表（Delete）
join-what-empty = 合并后的视频 · 还没有添加任何内容
join-what = 合并后的视频 · { $count } 个片段 · { $length }
join-held = 已拿起：鼠标滚轮滚动时间轴，Esc 放回原处
    .touch = 已拿起
zoom-in-tip = 放大（鼠标滚轮向前）
    .touch = 放大
zoom-fit = 全部显示
zoom-fit-tip = 显示整个合并时间轴
zoom-out-tip = 缩小（鼠标滚轮向后）
    .touch = 缩小
zoom-hint = 鼠标滚轮缩放；拖动片段可移动它
    .touch = 拖动片段可移动它
join-timeline-name = 合并时间轴：点击移动播放头，拖动片段可移动它
    .touch = 合并时间轴
join-timeline = 合并时间轴
join-scroll = 滚动合并时间轴
join-view = 合并时间轴中当前可见的部分
block-at = V{ $video } 中的 { $time }
block-to = 到 V{ $video } 中的 { $time }
block-from = 从 V{ $video } 中的 { $time }

## 录像是什么格式，以及片段为何不能与其他片段合并

codec-other = 其他编解码器
sound = { $codec } { $rate } kHz { $channels }
sound-mono = 单声道
sound-stereo = 立体声
sound-channels = { $count } 声道
format-fps = { $rate } fps
without-video = 无视频
without-sound = 无音轨
mismatch-settings = { $name } 录制时使用的 { $codec } 设置与其他片段不同。
mismatch-settings-video = { $name } 录制时使用的视频设置与其他片段不同。
mismatch-facts = { $name }：{ $it }。其他片段：{ $them }。
mismatch-rate = 只有 H.264 视频能以不同帧率合并。

## 文件无法打开或导出失败的原因

error-no-video = { $file }：该文件没有视频。
error-no-frames = { $file }：视频轨道没有帧。
error-nothing-to-copy = 该文件没有可复制的音频或视频。
error-file-nothing-to-copy = { $file }：该文件没有可复制的音频或视频。
error-nothing-to-join = 没有可合并的内容。
error-no-video-to-retime = 没有可按其他帧率播放的视频。
error-format-changes-in-the-part = 有轨道在该片段中途改变格式；不支持这种情况
error-format-changes-in-a-part = 有轨道在某个片段中途改变格式；不支持这种情况
error-offset = 合成偏移超出范围
error-no-folder = 无法确定程序所在的文件夹
