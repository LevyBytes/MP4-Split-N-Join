### MP4 Split N Join بالعربية. لكل رسالة الاسم نفسه الذي في en.ftl؛ والرسالة الناقصة أو التي فيها خطأ تظهر بالإنجليزية.

language-name = العربية

## القوائم

list-and = { $rest } و{ $last }
list-comma = { "، " }
format-comma = { "، " }
full-stop = { $text }. { $next }
next-sentence = { $text } { $next }

## المفاتيح

key-space = مسافة
key-left-right = السهم الأيسر، السهم الأيمن
key-shift-left = Shift+السهم الأيسر
key-shift-right = Shift+السهم الأيمن
key-shift-left-right = السهم الأيسر مع Shift، السهم الأيمن مع Shift
key-up-down = السهم العلوي، السهم السفلي
key-alt-left-right = السهم الأيسر مع Alt، السهم الأيمن مع Alt
key-delete = Delete
key-del = Del
key-ctrl-tab = Ctrl+Tab، Ctrl+Shift+Tab
key-ctrl-w = Ctrl+W
key-esc = Esc
key-ctrl-o = Ctrl+O
key-alt-x = Alt+X
key-wheel = عجلة الفأرة

## شريط الأدوات

toolbar-more = المزيد: السمة، اللغة، الإعدادات، الجلسات، التحديثات، المفاتيح، حول
toolbar-more-tip = السمة، اللغة، الجلسات، التحديثات، المفاتيح، حول
toolbar-open = فتح…
toolbar-open-name = فتح تسجيل (Ctrl+O)
    .touch = فتح تسجيل
toolbar-open-tip = Ctrl+O، أو أفلت الملفات على النافذة
export-cancel = إلغاء
export-cancel-name = إلغاء التصدير (Esc)
    .touch = إلغاء التصدير
export-parts = { $count ->
    [0] تصدير
    [one] تصدير جزء واحد
    [two] تصدير جزأين
    [few] تصدير { $count } أجزاء
    [many] تصدير { $count } جزءًا
   *[other] تصدير { $count } جزء
}
export-split-tip = كتابة الأجزاء المُبقاة في { $folder }
export-tip-open = افتح تسجيلًا أولًا
export-tip-busy = جارٍ التصدير
export-tip-keep = قسّم التسجيل وأبقِ جزءًا واحدًا على الأقل
export-tip-add = أضف أجزاءً إلى الدمج أولًا
export-tip-mismatch = أحد الأجزاء لا يطابق الأجزاء الأخرى؛ أزله أولًا
export-join = تصدير الفيديو المدموج
export-join-tip = كتابة الفيديو المدموج في { $file }
progress-part = جارٍ كتابة الجزء { $index } من { $count }
progress-join = جارٍ كتابة الفيديو المدموج
progress-elapsed = { $percent } % · مضى { $time }
progress-name = { $label }، { $percent } بالمئة

## علامات التبويب

tab-close-name = إغلاق V{ $number } (Ctrl+W)
    .touch = إغلاق V{ $number }
tab-close-tip = إغلاق (Ctrl+W)
tab-error = تعذّر عرض الصورة: { $error }
tabs-scroll = تمرير علامات التبويب
decoding-gpu = فك الترميز على بطاقة الرسومات
decoding-cpu = فك الترميز برمجيًا
video-short = { $height }p · { $rate } fps · { $length }
video-facts = { $width } × { $height } · { $rate } fps · { $length } · { $size }

## قائمة المزيد (⋯)

menu-theme = السمة
menu-follow-windows = مثل Windows
menu-follow-system = مثل النظام
theme-light = فاتحة
theme-dark = داكنة
menu-language = اللغة
menu-language-open = اللغة…
menu-language-windows = لغة عرض Windows
menu-language-system = لغة النظام
menu-remember = تذكّر الإعدادات
menu-remember-tip = يحفظ السمة واللغة والمجلدات والتسجيلات الأخيرة وموضع النافذة والجلسة (الفيديوهات المفتوحة مع نقاط تقسيمها، والدمج) في mp4splitnjoin.json بجوار البرنامج. إيقافه يحذف ذلك الملف.
menu-remember-failed = تعذّر تذكّر الإعدادات
menu-export-session = تصدير الجلسة…
menu-import-session = استيراد جلسة…
menu-updates = التحقق من التحديثات
menu-keys = المفاتيح
menu-about = حول

## مربعات الحوار

dialog-ok = موافق
dialog-yes = نعم
dialog-no = لا
keys-title = المفاتيح
keys-play = تشغيل أو إيقاف مؤقت (أو انقر على الصورة)
    .touch = تشغيل أو إيقاف مؤقت
keys-frame = إطار واحد للخلف أو للأمام (إطار رئيسي واحد عند القص على الإطارات الرئيسية)
keys-second = ثانية واحدة للخلف أو للأمام
keys-wheel = فوق الصورة أو فوق الأزرار التي تحتها: مؤشر التشغيل للخلف أو للأمام، بعُشر طول الشريط السفلي مع كل نقرة من العجلة
keys-jump = نقطة التقسيم السابقة أو التالية، أو نقطة الوصل في وضع الدمج (البداية أو النهاية إن لم توجد)
keys-split = التقسيم عند الإطار المعروض
keys-keep = إبقاء الجزء عند مؤشر التشغيل أو تخطيه
keys-mode = وضع الدمج، أو العودة إلى وضع التقسيم
keys-move = وضع الدمج: نقل الجزء عند مؤشر التشغيل مكانًا واحدًا إلى الأمام أو إلى الخلف
keys-remove = وضع الدمج: إخراج الجزء عند مؤشر التشغيل من الدمج
keys-videos = الفيديو التالي أو السابق
keys-close = إغلاق الفيديو المعروض
keys-cancel = إلغاء تصدير، أو إرجاع جزء يجري سحبه
keys-open = فتح تسجيلات (أو إفلاتها على النافذة)
keys-quit = خروج
about-summary = قسّم تسجيلات MP4 إلى أجزاء وادمج أجزاءً منها، دون إعادة الترميز.
about-story = هذا المشروع مستوحى من MP4Splitter من MP4Tools لمطوّره Alex Thuering. استخدمت تطبيقه كثيرًا على مر السنين لقص تسجيلات MP4 من OBS وXSplit ولأُعدّ بسرعة مقاطع من جلسات ألعاب الفيديو يسهل عليّ مشاركتها مع مجموعات اللعب التي أشارك فيها. ما كان يميز MP4split آنذاك أنه لا يعيد الترميز إطلاقًا، فلا تفقد المقاطع التي يصدّرها شيئًا من جودتها. لكن Split وJoin كانا تطبيقين منفصلين، مع أنهما في رأيي كان يجب أن يكونا تطبيقًا واحدًا؛ وكان من المزعج ضبط الإطار المطلوب، وكان شريط التقدّم يتأخر بشكل فظيع كلما حرّكته، وكانت الواجهة تحتاج إلى إصلاح شامل. وهنا يأتي دور هذا المشروع، MP4 Split N Join. تصميم واجهة مدعوم بالأبحاث، واستجابة أسرع بكثير، وتقسيم ودمج عبر عدة مقاطع فيديو في تطبيق واحد، والميزة المفضلة لدي: بلا إعادة ترميز.
about-source = الشيفرة المصدرية:
about-support = ادعم هذا المشروع:
about-built = قراءة MP4 وكتابته وفك الترميز والتوقيت: FilmCraft وcraft-libs.
about-fonts = النص: Atkinson Hyperlegible Next، مع Noto Sans Arabic وNoto Sans Devanagari وNoto Sans SC؛ الأوقات: Cascadia Mono.
about-decoding = فك ترميز الفيديو: { $how }.
decoding-hardware = بالعتاد ({ $name })، وبرمجيًا حين يتعذر ذلك
decoding-software = برمجيًا ({ $reason })
about-licence = الترخيص: GNU Affero General Public License، الإصدار 3 فقط.
about-warranty = يأتي دون أي ضمان. يمكنك مشاركته وتعديله وفق هذا الترخيص، ونصه الكامل في التراخيص والإشعارات.
about-notices = التراخيص والإشعارات…
licences-title = التراخيص والإشعارات
licences-intro = MP4 Split N Join مرخص بموجب GNU Affero General Public License، الإصدار 3 فقط، ويأتي نصه أولًا أدناه. وهو مبني من البرمجيات والخطوط المدرجة بعده، ولكل منها ترخيصه.
agents-failed = لا يستطيع الوكلاء الوصول إلى هذه النافذة

## الفتح والإغلاق والتصدير

open-title = فتح تسجيل
open-filter = تسجيلات MP4
open-all = كل الملفات
open-failed = تعذّر فتح التسجيل
title-joined = الفيديو المدموج - { $product }
close-title = إغلاق الفيديو؟
close-text = { $count ->
    [one] لدى V{ $number } جزء واحد في الدمج. هل تريد إغلاق الفيديو وإزالة هذا الجزء من الدمج؟
    [two] لدى V{ $number } جزآن في الدمج. هل تريد إغلاق الفيديو وإزالة هذين الجزأين من الدمج؟
    [few] لدى V{ $number } { $count } أجزاء في الدمج. هل تريد إغلاق الفيديو وإزالة هذه الأجزاء من الدمج؟
    [many] لدى V{ $number } { $count } جزءًا في الدمج. هل تريد إغلاق الفيديو وإزالة هذه الأجزاء من الدمج؟
   *[other] لدى V{ $number } { $count } جزء في الدمج. هل تريد إغلاق الفيديو وإزالة هذه الأجزاء من الدمج؟
}
replace-title = استبدال الملفات؟
replace-where = { $count ->
    [one] هذا الملف موجود بالفعل في { $folder }:
    [two] هذان الملفان موجودان بالفعل في { $folder }:
   *[other] هذه الملفات موجودة بالفعل في { $folder }:
}
replace-ask = { $count ->
    [one] هل تريد استبداله؟
    [two] هل تريد استبدالهما؟
   *[other] هل تريد استبدالها؟
}
export-done = { $count ->
    [one] كُتب ملف واحد في { $folder } خلال { $seconds } ث. لم يُعَد ترميز أي شيء.
    [two] كُتب ملفان في { $folder } خلال { $seconds } ث. لم يُعَد ترميز أي شيء.
    [few] كُتبت { $count } ملفات في { $folder } خلال { $seconds } ث. لم يُعَد ترميز أي شيء.
    [many] كُتب { $count } ملفًا في { $folder } خلال { $seconds } ث. لم يُعَد ترميز أي شيء.
   *[other] كُتب { $count } ملف في { $folder } خلال { $seconds } ث. لم يُعَد ترميز أي شيء.
}
export-cancelled = أُلغي التصدير. حُذف الملف غير المكتمل.
export-failed = فشل التصدير: { $error }

## الجلسات

session-export-title = تصدير الجلسة
session-import-title = استيراد جلسة
session-filter = ملفات الجلسات
session-file = جلسة { $name }
session-replace = استيراد هذه الجلسة يغلق الفيديوهات المفتوحة ويستبدل الدمج. هل تريد استيرادها؟
session-export-failed = تعذّر تصدير الجلسة
session-import-failed = تعذّر استيراد الجلسة
session-incomplete = تُرك جزء من الجلسة
session-not-found = { $name }: ليس في المكان الذي تذكره الجلسة، ولا بجوار ملف الجلسة.
session-changed = { $name }: تغيّر منذ حفظ الجلسة، أو لم يعد يُفتح.
session-join-left-out = { $count ->
    [one] استُبعد جزء واحد من الدمج مع الفيديو الخاص به.
    [two] استُبعد جزآن من الدمج مع الفيديوهات الخاصة بهما.
    [few] استُبعدت { $count } أجزاء من الدمج مع الفيديوهات الخاصة بها.
    [many] استُبعد { $count } جزءًا من الدمج مع الفيديوهات الخاصة بها.
   *[other] استُبعد { $count } جزء من الدمج مع الفيديوهات الخاصة بها.
}
session-not-session = هذا الملف ليس جلسة MP4 Split N Join.
session-newer = هذه الجلسة حفظها إصدار أحدث من MP4 Split N Join. حدّث البرنامج لفتحها.
session-unreadable = تعذّرت قراءة ملف الجلسة هذا: { $reason }

## التحقق من التحديثات

updates-title = التحقق من التحديثات
updates-checking = جارٍ سؤال GitHub عن أحدث إصدار…
updates-latest = { $version } هو أحدث إصدار.
updates-newer = صدر الإصدار { $version }، والإصدار الحالي { $current }. نزّله من صفحة إصداره:
updates-open = MP4 Split N Join { $version }
updates-none = لا يوجد على GitHub أي إصدار بعد.
updates-failed = تعذّر سؤال GitHub: { $reason }. كل الإصدارات في صفحة الإصدارات:
updates-releases = الإصدارات

## الأحجام والأوقات

size-gb = { $size } غيغابايت
size-mb = { $size } ميغابايت
size-kb = { $size } كيلوبايت
ago-now = الآن
ago-minutes = { $count ->
    [one] منذ دقيقة
    [two] منذ دقيقتين
    [few] منذ { $count } دقائق
   *[other] منذ { $count } دقيقة
}
ago-hours = { $count ->
    [one] منذ ساعة
    [two] منذ ساعتين
    [few] منذ { $count } ساعات
   *[other] منذ { $count } ساعة
}
ago-yesterday = أمس
ago-days = { $count ->
    [two] منذ يومين
    [few] منذ { $count } أيام
    [many] منذ { $count } يومًا
   *[other] منذ { $count } يوم
}

## النافذة الفارغة والصورة والعمود الأيمن

drop-title = أفلت التسجيلات هنا
drop-formats = MP4 أو MOV أو M4V. تُنسخ الأجزاء ولا يُعاد ترميزها أبدًا.
drop-open = فتح تسجيل…
picture-name = صورة الفيديو. انقر للتشغيل أو الإيقاف المؤقت.
    .touch = صورة الفيديو. تشغيل أو إيقاف مؤقت.
picture-join-name = صورة الفيديو المدموج. انقر للتشغيل أو الإيقاف المؤقت.
    .touch = صورة الفيديو المدموج. تشغيل أو إيقاف مؤقت.
picture-tag = { $time } في { $name }
join-add-hint = أضف أجزاءً من أجزاء الدمج على اليمين
status-folder = إظهار في المجلد
status-play-join = تشغيل الملف
status-play-split = تشغيل الملف الأول
save-to = الحفظ في
save-change = تغيير…
save-change-tip = اختر المجلد الذي تُكتب فيه الملفات
save-change-name = تغيير مجلد الحفظ
recent-title = التسجيلات الأخيرة
recent-empty = تظهر هنا التسجيلات التي تفتحها.
recent-open = فتح { $name }
recent-missing = غير موجود حيث كان
recent-opened = { $length } · { $size } · فُتح { $ago }
column-width-name = عرض العمود الأيمن
column-width-value = { $percent } بالمئة

## التشغيل وتحريك مؤشر التشغيل

play-pause = إيقاف مؤقت (مسافة)
    .touch = إيقاف مؤقت
play-play = تشغيل (مسافة)
    .touch = تشغيل
second-back = −1 ث
second-back-name = ثانية واحدة للخلف (Shift+السهم الأيسر)
    .touch = ثانية واحدة للخلف
second-forward = +1 ث
second-forward-name = ثانية واحدة للأمام (Shift+السهم الأيمن)
    .touch = ثانية واحدة للأمام
step-back = الإطار السابق (السهم الأيسر)
    .touch = الإطار السابق
step-forward = الإطار التالي (السهم الأيمن)
    .touch = الإطار التالي
step-back-keyframe = الإطار الرئيسي السابق (السهم الأيسر)
    .touch = الإطار الرئيسي السابق
step-forward-keyframe = الإطار الرئيسي التالي (السهم الأيمن)
    .touch = الإطار الرئيسي التالي
step-back-seams = الإطار السابق، عبر نقاط الوصل (السهم الأيسر)
    .touch = الإطار السابق، عبر نقاط الوصل
jump-split-back = نقطة التقسيم السابقة (السهم العلوي)
    .touch = نقطة التقسيم السابقة
jump-split-back-tip = نقطة التقسيم السابقة، أو البداية (السهم العلوي)
jump-split-next = نقطة التقسيم التالية (السهم السفلي)
    .touch = نقطة التقسيم التالية
jump-split-next-tip = نقطة التقسيم التالية، أو النهاية (السهم السفلي)
jump-seam-back = نقطة الوصل السابقة (السهم العلوي)
    .touch = نقطة الوصل السابقة
jump-seam-back-tip = نقطة الوصل السابقة، أو البداية (السهم العلوي)
jump-seam-next = نقطة الوصل التالية (السهم السفلي)
    .touch = نقطة الوصل التالية
jump-seam-next-tip = نقطة الوصل التالية، أو النهاية (السهم السفلي)
time-tip = اكتب وقتًا واضغط Enter
time-name = الموضع
time-join-tip = اكتب وقتًا في الفيديو المدموج واضغط Enter
time-join-name = الموضع في الفيديو المدموج
time-of = من { $total }
time-frame = الإطار { $frame }

## شريط التفاصيل أسفل الخط الزمني

span-whole-recording = التسجيل كله
span-whole-join = الفيديو المدموج كله
span-seconds = { $count ->
    [1] ثانية واحدة حول مؤشر التشغيل
    [2] ثانيتان حول مؤشر التشغيل
    [5] خمس ثوانٍ حول مؤشر التشغيل
    [10] عشر ثوانٍ حول مؤشر التشغيل
    [20] عشرون ثانية حول مؤشر التشغيل
    [30] ثلاثون ثانية حول مؤشر التشغيل
    [few] { $count } ثوانٍ حول مؤشر التشغيل
   *[other] { $count } ثانية حول مؤشر التشغيل
}
span-minutes = { $count ->
    [1] دقيقة واحدة حول مؤشر التشغيل
    [2] دقيقتان حول مؤشر التشغيل
    [5] خمس دقائق حول مؤشر التشغيل
    [10] عشر دقائق حول مؤشر التشغيل
    [20] عشرون دقيقة حول مؤشر التشغيل
    [30] ثلاثون دقيقة حول مؤشر التشغيل
    [few] { $count } دقائق حول مؤشر التشغيل
   *[other] { $count } دقيقة حول مؤشر التشغيل
}
span-hours = { $count ->
    [1] ساعة واحدة حول مؤشر التشغيل
    [2] ساعتان حول مؤشر التشغيل
    [5] خمس ساعات حول مؤشر التشغيل
    [10] عشر ساعات حول مؤشر التشغيل
    [few] { $count } ساعات حول مؤشر التشغيل
   *[other] { $count } ساعة حول مؤشر التشغيل
}
legend-playhead = مؤشر التشغيل
legend-keyframe = إطار رئيسي
legend-split = تقسيم
legend-seam = نقطة وصل
detail-name = { $span }: انقر أو اسحب لتحريك مؤشر التشغيل؛ وعجلة الفأرة تعرض أكثر أو أقل
    .touch = { $span }
detail-join = { $span } في الفيديو المدموج
mark-split = تقسيم { $time }
mark-seam = نقطة وصل { $time }

## وضع التقسيم

cut-at = القص عند
cut-exact = إطار دقيق
cut-keyframe = إطار رئيسي
split-here = قسّم هنا
split-here-name = قسّم هنا (S)
    .touch = قسّم هنا
split-here-tip = التقسيم عند الإطار المعروض (S)
split-title = أجزاء التقسيم
split-count = { $parts ->
    [one] جزء واحد
    [two] جزآن
    [few] { $parts } أجزاء
    [many] { $parts } جزءًا
   *[other] { $parts } جزء
} · { $points ->
    [one] نقطة تقسيم واحدة
    [two] نقطتا تقسيم
    [few] { $points } نقاط تقسيم
   *[other] { $points } نقطة تقسيم
}
split-none = لا توجد نقاط تقسيم بعد
split-keeping = المُبقى { $kept } · { $length } · نحو { $size }
split-help = انتقل إلى إطار واضغط قسّم هنا (S). كل تقسيم يضيف جزءًا؛ اختر إبقاء أو تخطٍّ لكل جزء.
    .touch = انتقل إلى إطار واضغط قسّم هنا. كل تقسيم يضيف جزءًا؛ اختر إبقاء أو تخطٍّ لكل جزء.
split-chooser-name = أجزاء التقسيم لـ V{ $number }؛ اختر فيديو آخر
chooser-none = لا توجد نقاط تقسيم
chooser-parts = { $parts ->
    [one] جزء واحد
    [two] جزآن
    [few] { $parts } أجزاء
    [many] { $parts } جزءًا
   *[other] { $parts } جزء
}، المُبقى { $kept }
part-skipped = متخطّى
part-written = مكتوب
part-writing = جارٍ الكتابة { $percent } %
part-waiting = في الانتظار
part-tag = الجزء { $n }
part-name = الجزء { $n }، { $span }: انتقل إلى بدايته
time-span = من { $from } إلى { $to }
part-keep-name = إبقاء الجزء { $n } (K للجزء عند مؤشر التشغيل)
    .touch = إبقاء الجزء { $n }
part-kept-name = الجزء { $n }، مُبقى
part-skipped-name = الجزء { $n }، متخطّى
keep = إبقاء
skip = تخطٍّ
parts-remove-after = إزالة التقسيم بعد هذا الجزء
parts-remove-before = إزالة التقسيم قبل هذا الجزء
parts-remove-all = إزالة كل نقاط التقسيم
exists-lead = { $count ->
    [one] يوجد ملف واحد بالفعل:
    [two] يوجد ملفان بالفعل:
    [few] توجد { $count } ملفات بالفعل:
    [many] يوجد { $count } ملفًا بالفعل:
   *[other] يوجد { $count } ملف بالفعل:
}
exists-more = { $first } و{ $second } و{ $more } غيرها
exists-ask = { $count ->
    [one] سيُطلب تأكيدك قبل استبداله.
    [two] سيُطلب تأكيدك قبل استبدالهما.
   *[other] سيُطلب تأكيدك قبل استبدالها.
}
timeline-whole = التسجيل كله، V{ $number }
timeline-drag = اسحب لتحريك مؤشر التشغيل
timeline-parts-drag = { $parts ->
    [one] جزء واحد
    [two] جزآن
    [few] { $parts } أجزاء
    [many] { $parts } جزءًا
   *[other] { $parts } جزء
} · اسحب لتحريك مؤشر التشغيل
timeline-view = { $span }: ما يعرضه الشريط أدناه
timeline-frames = { $length } · الإطارات: { $frames }
timeline-here = { $time } · الإطار { $frame }
timeline-value = { $time }، الإطار { $frame }
name-value = { $what }: { $value }
timeline-position = الموضع في التسجيل

## وضع الدمج

join-title = أجزاء الدمج
join-count = { $parts ->
    [one] جزء واحد
    [two] جزآن
    [few] { $parts } أجزاء
    [many] { $parts } جزءًا
   *[other] { $parts } جزء
} من { $videos ->
    [one] فيديو واحد
    [two] مقطعي فيديو
    [few] { $videos } مقاطع فيديو
   *[other] { $videos } مقطع فيديو
}
join-bar-empty = لا شيء بعد: افتحه لإضافة أجزاء من أي فيديو مفتوح
join-bar-name = أجزاء الدمج: فتح وضع الدمج (J)
    .touch = أجزاء الدمج: فتح وضع الدمج
split-bar-name = أجزاء التقسيم: العودة إلى تقسيم V{ $number } (J)
    .touch = أجزاء التقسيم: العودة إلى تقسيم V{ $number }
join-nothing = لم يُضف شيء بعد
join-summary = { $length } · نحو { $size }
join-in-order = في الدمج، بالترتيب
join-empty-help = لا شيء بعد. كل زر تحت إضافة أجزاء يضيف ذلك الجزء إلى نهاية الدمج.
join-add-parts = إضافة أجزاء
join-retimed = { $rate } fps: سرعة ×{ $speed }، بلا صوت
join-mismatch-note = { $why } دمجه يتطلب إعادة الترميز، لذا ينتظر التصدير حتى تتم إزالته.
join-one = جزء واحد حتى الآن: { $format }. يجب أن تطابقه الأجزاء التي تضيفها كي تُدمج دون إعادة الترميز.
join-match = { $count ->
    [2] الجزآن متطابقان: { $format }. يُدمجان دون إعادة الترميز.
   *[other] كل الأجزاء الـ { $count } متطابقة: { $format }. تُدمج دون إعادة الترميز.
}
join-rate-title = معدل إطارات الفيديو المدموج
rate-lowest = الأدنى، { $rate }
rate-highest = الأعلى، { $rate }
rate-custom = مخصص…
rate-custom-name = معدل إطارات مخصص، إطارات في الثانية
unit-fps = fps
join-retime-lead = { $count ->
    [2] يُدمج الجزآن دون إعادة الترميز: { $format }.
   *[other] تُدمج كل الأجزاء الـ { $count } دون إعادة الترميز: { $format }.
}
join-retime-group = { $count ->
    [one] سُجّل الجزء { $list } بمعدل { $rate } fps. عند { $target } تبقى كل الإطارات ويُشغَّل الجزء بسرعة ×{ $speed } بلا صوت.
    [two] سُجّل الجزآن { $list } بمعدل { $rate } fps. عند { $target } تبقى كل الإطارات ويُشغَّلان بسرعة ×{ $speed } بلا صوت.
   *[other] سُجّلت الأجزاء { $list } بمعدل { $rate } fps. عند { $target } تبقى كل الإطارات وتُشغَّل بسرعة ×{ $speed } بلا صوت.
}
tape-word = تنبيه
tape-hide = إخفاء هذا التنبيه
tape-rates = { $which ->
    [lowest] اكتُشفت معدلات إطارات مختلفة في الفيديوهات، وسيُستخدم الأدنى: { $rate } fps
    [highest] اكتُشفت معدلات إطارات مختلفة في الفيديوهات، وسيُستخدم الأعلى: { $rate } fps
   *[custom] اكتُشفت معدلات إطارات مختلفة في الفيديوهات، وسيُستخدم المعدل المخصص: { $rate } fps
}
tape-rates-action = اختيار معدل الإطارات
tape-mismatch = { $count ->
    [one] { $list } لا يطابق الأجزاء الأخرى: أزله للتصدير
    [two] { $list } لا يطابقان الأجزاء الأخرى: أزلهما للتصدير
   *[other] { $list } لا تطابق الأجزاء الأخرى: أزلها للتصدير
}
tape-show = إظهار { $name } في أجزاء الدمج
join-row-name = { $label }، { $length }: الانتقال إليه في الفيديو المدموج
join-row-facts = { $width } × { $height } · { $rate } fps
join-row-remove-name = إزالة { $label } من الدمج
join-row-remove-tip = إزالة من الدمج (Delete للجزء عند مؤشر التشغيل)
join-menu-remove = إزالة من الدمج
join-menu-remove-before = إزالة الأجزاء التي قبل هذا الجزء
join-menu-remove-after = إزالة الأجزاء التي بعد هذا الجزء
join-menu-remove-all = إزالة كل الأجزاء من الدمج
add-name = إضافة { $label }، { $length }
add-name-skipped = إضافة { $label }، { $length }، متخطّى في أجزاء التقسيم
add-name-used = إضافة { $label }، { $length }، موجود بالفعل في الدمج
add-skipped-tip = { $label } متخطّى في أجزاء التقسيم: اختر إبقاء هناك لإضافته
join-earlier-name = نقل { $label } إلى الأمام (Alt+السهم الأيسر)
    .touch = نقل { $label } إلى الأمام
join-later-name = نقل { $label } إلى الخلف (Alt+السهم الأيمن)
    .touch = نقل { $label } إلى الخلف
join-earlier-tip = مكان واحد إلى الأمام (Alt+السهم الأيسر)
join-later-tip = مكان واحد إلى الخلف (Alt+السهم الأيمن)
join-selected = المحدد
join-remove = إزالة
join-remove-name = إزالة { $label } من الدمج (Delete)
    .touch = إزالة { $label } من الدمج
join-remove-tip = إخراج الجزء عند مؤشر التشغيل من الدمج (Delete)
join-what-empty = الفيديو المدموج · لم يُضف شيء بعد
join-what = { $count ->
    [one] الفيديو المدموج · جزء واحد · { $length }
    [two] الفيديو المدموج · جزآن · { $length }
    [few] الفيديو المدموج · { $count } أجزاء · { $length }
    [many] الفيديو المدموج · { $count } جزءًا · { $length }
   *[other] الفيديو المدموج · { $count } جزء · { $length }
}
join-held = ممسوك: عجلة الفأرة تمرر الخط الزمني، وEsc يعيده
    .touch = ممسوك
zoom-in-tip = تكبير (عجلة الفأرة بعيدًا عنك)
    .touch = تكبير
zoom-fit = عرض الكل
zoom-fit-tip = عرض الخط الزمني للدمج كاملًا
zoom-out-tip = تصغير (عجلة الفأرة نحوك)
    .touch = تصغير
zoom-hint = عجلة الفأرة تكبّر وتصغّر؛ اسحب جزءًا لنقله
    .touch = اسحب جزءًا لنقله
join-timeline-name = الخط الزمني للدمج: انقر لتحريك مؤشر التشغيل، واسحب جزءًا لنقله
    .touch = الخط الزمني للدمج
join-timeline = الخط الزمني للدمج
join-scroll = تمرير الخط الزمني للدمج
join-view = الجزء الظاهر من الخط الزمني للدمج
block-at = { $time } في V{ $video }
block-to = حتى { $time } في V{ $video }
block-from = من { $time } في V{ $video }

## ما هو التسجيل، ولماذا لا يُدمج جزء مع الأجزاء الأخرى

codec-other = ترميز آخر
sound = { $codec } { $rate } كيلوهرتز { $channels }
sound-mono = أحادي
sound-stereo = ستيريو
sound-channels = { $count ->
    [few] { $count } قنوات
   *[other] { $count } قناة
}
format-fps = { $rate } fps
without-video = بلا فيديو
without-sound = بلا صوت
mismatch-settings = سُجّل { $name } بإعدادات { $codec } تختلف عن إعدادات الأجزاء الأخرى.
mismatch-settings-video = سُجّل { $name } بإعدادات فيديو تختلف عن إعدادات الأجزاء الأخرى.
mismatch-facts = { $name } هو { $it }؛ والأجزاء الأخرى { $them }.
mismatch-rate = فيديوهات H.264 وحدها تُدمج بمعدلات إطارات مختلفة.

## لماذا يتعذر فتح ملف، أو يفشل تصدير

error-no-video = { $file }: لا يحتوي الملف على فيديو.
error-no-frames = { $file }: مسار الفيديو لا يحتوي على إطارات.
error-nothing-to-copy = لا يحتوي الملف على صوت أو فيديو لنسخه.
error-file-nothing-to-copy = { $file }: لا يحتوي الملف على صوت أو فيديو لنسخه.
error-nothing-to-join = لا يوجد ما يُدمج.
error-no-video-to-retime = لا يوجد فيديو لتشغيله بمعدل إطارات آخر.
error-format-changes-in-the-part = يغيّر أحد المسارات تنسيقه في منتصف الجزء؛ وهذا غير مدعوم
error-format-changes-in-a-part = يغيّر أحد المسارات تنسيقه في منتصف أحد الأجزاء؛ وهذا غير مدعوم
error-offset = إزاحة التركيب خارج النطاق
error-no-folder = مجلد البرنامج غير معروف
