### MP4 Split N Join हिन्दी में। हर संदेश का नाम en.ftl जैसा ही है; जो संदेश नहीं है या जिसमें गलती है, वह अंग्रेज़ी में दिखता है।

language-name = हिन्दी

## सूचियाँ

list-and = { $rest } और { $last }
list-comma = { ", " }
format-comma = { ", " }
full-stop = { $text }। { $next }
next-sentence = { $text } { $next }

## कुंजियाँ

key-space = स्पेस
key-left-right = बायाँ तीर, दायाँ तीर
key-shift-left = Shift+बायाँ तीर
key-shift-right = Shift+दायाँ तीर
key-shift-left-right = Shift+बायाँ तीर, Shift+दायाँ तीर
key-up-down = ऊपर तीर, नीचे तीर
key-alt-left-right = Alt+बायाँ तीर, Alt+दायाँ तीर
key-delete = Delete
key-del = Del
key-ctrl-tab = Ctrl+Tab, Ctrl+Shift+Tab
key-ctrl-w = Ctrl+W
key-esc = Esc
key-ctrl-o = Ctrl+O
key-alt-x = Alt+X
key-wheel = माउस व्हील

## टूलबार

toolbar-more = और: थीम, भाषा, सेटिंग, सत्र, अपडेट, कुंजियाँ, परिचय
toolbar-more-tip = थीम, भाषा, सत्र, अपडेट, कुंजियाँ, परिचय
toolbar-open = खोलें…
toolbar-open-name = रिकॉर्डिंग खोलें (Ctrl+O)
    .touch = रिकॉर्डिंग खोलें
toolbar-open-tip = Ctrl+O, या फ़ाइलों को विंडो पर छोड़ें
export-cancel = रद्द करें
export-cancel-name = निर्यात रद्द करें (Esc)
    .touch = निर्यात रद्द करें
export-parts = { $count ->
    [0] निर्यात करें
   *[other] { $count } भाग निर्यात करें
}
export-split-tip = रखे गए भाग { $folder } में लिखें
export-tip-open = पहले कोई रिकॉर्डिंग खोलें
export-tip-busy = निर्यात हो रहा है
export-tip-keep = रिकॉर्डिंग को विभाजित करें और कम से कम एक भाग रखें
export-tip-add = पहले जोड़ सूची में भाग डालें
export-tip-mismatch = एक भाग बाकी भागों से मेल नहीं खाता; पहले उसे हटाएँ
export-join = जुड़ा हुआ वीडियो निर्यात करें
export-join-tip = जुड़ा हुआ वीडियो { $file } में लिखें
progress-part = { $count } में से भाग { $index } लिखा जा रहा है
progress-join = जुड़ा हुआ वीडियो लिखा जा रहा है
progress-elapsed = { $percent } % · बीता समय: { $time }
progress-name = { $label }, { $percent } प्रतिशत

## टैब

tab-close-name = V{ $number } बंद करें (Ctrl+W)
    .touch = V{ $number } बंद करें
tab-close-tip = बंद करें (Ctrl+W)
tab-error = चित्र नहीं दिखाया जा सकता: { $error }
tabs-scroll = टैब स्क्रॉल करें
decoding-gpu = ग्राफ़िक्स कार्ड पर डिकोडिंग
decoding-cpu = सॉफ़्टवेयर में डिकोडिंग
video-short = { $height }p · { $rate } fps · { $length }
video-facts = { $width } × { $height } · { $rate } fps · { $length } · { $size }

## और मेन्यू (⋯)

menu-theme = थीम
menu-follow-windows = Windows जैसा
menu-follow-system = सिस्टम जैसा
theme-light = हल्का
theme-dark = गहरा
menu-language = भाषा
menu-language-open = भाषा…
menu-language-windows = Windows की प्रदर्शन भाषा
menu-language-system = सिस्टम की भाषा
menu-remember = सेटिंग याद रखें
menu-remember-tip = थीम, भाषा, फ़ोल्डर, हाल की रिकॉर्डिंग, विंडो की जगह और सत्र (खुले वीडियो उनके विभाजन बिंदुओं सहित, और जोड़ सूची) को प्रोग्राम के पास mp4splitnjoin.json में रखता है। यह विकल्प बंद करने पर वह फ़ाइल हट जाती है।
menu-remember-failed = सेटिंग याद नहीं रखी जा सकी
menu-export-session = सत्र निर्यात करें…
menu-import-session = सत्र आयात करें…
menu-updates = अपडेट जाँचें
menu-keys = कुंजियाँ
menu-about = परिचय

## संवाद

dialog-ok = ठीक है
dialog-yes = हाँ
dialog-no = नहीं
keys-title = कुंजियाँ
keys-play = चलाएँ या रोकें (या चित्र पर क्लिक करें)
    .touch = चलाएँ या रोकें
keys-frame = एक फ़्रेम पीछे या आगे (कीफ़्रेम पर काटते समय एक कीफ़्रेम)
keys-second = एक सेकंड पीछे या आगे
keys-wheel = चित्र पर या उसके नीचे के बटनों पर: प्लेहेड पीछे या आगे, व्हील के हर कदम पर नीचे की पट्टी की लंबाई का दसवाँ भाग
keys-jump = पिछला या अगला विभाजन बिंदु, या जोड़ने के मोड में जोड़ बिंदु (कोई न हो तो शुरुआत या अंत)
keys-split = दिखाए गए फ़्रेम पर विभाजित करें
keys-keep = प्लेहेड वाला भाग रखें या छोड़ें
keys-mode = जोड़ने के मोड में जाएँ या विभाजन मोड में लौटें
keys-move = जोड़ने का मोड: प्लेहेड वाले भाग को एक जगह पहले या बाद में ले जाएँ
keys-remove = जोड़ने का मोड: प्लेहेड वाले भाग को जोड़ सूची से हटाएँ
keys-videos = अगला या पिछला वीडियो
keys-close = दिखाया गया वीडियो बंद करें
keys-cancel = निर्यात रद्द करें, या खींचे जा रहे भाग को वापस रखें
keys-open = रिकॉर्डिंग खोलें (या उन्हें विंडो पर छोड़ें)
keys-quit = बाहर निकलें
about-summary = MP4 रिकॉर्डिंग को भागों में विभाजित करें और उनके भागों को जोड़ें, दोबारा एन्कोड किए बिना।
about-story = यह प्रोजेक्ट Alex Thuering के MP4Tools के MP4Splitter से प्रेरित है। मैंने सालों तक उनके ऐप का खूब इस्तेमाल किया, ताकि OBS और XSplit की MP4 रिकॉर्डिंग से गेमिंग सेशन की छोटी क्लिप जल्दी बना सकूँ और उन्हें अपने गेमिंग ग्रुपों में आसानी से शेयर कर सकूँ। उस समय MP4split की खास बात यह थी कि वह बिल्कुल भी ट्रांसकोड नहीं करता था, इसलिए उसकी निर्यात की गई क्लिप की गुणवत्ता कभी कम नहीं होती थी। लेकिन Split और Join अलग-अलग ऐप थे, जबकि मेरी राय में उन्हें एक ही ऐप होना चाहिए था; फ़्रेम चुनना झंझट भरा था, स्क्रबर बहुत ज़्यादा अटकता था, और इंटरफ़ेस को बड़े बदलाव की ज़रूरत थी। यहीं यह प्रोजेक्ट, MP4 Split N Join, काम आता है। शोध पर आधारित इंटरफ़ेस डिज़ाइन, पहले से कहीं तेज़ प्रतिक्रिया, एक ही ऐप में कई वीडियो को विभाजित करना और जोड़ना, और जो मुझे सबसे ज़्यादा पसंद है: कोई ट्रांसकोडिंग नहीं।
about-source = सोर्स कोड:
about-support = इस प्रोजेक्ट को सहयोग दें:
about-built = MP4 पढ़ना और लिखना, डिकोडिंग और मीडिया टाइमिंग: FilmCraft और craft-libs।
about-fonts = पाठ: Atkinson Hyperlegible Next, साथ में Noto Sans Arabic, Noto Sans Devanagari और Noto Sans SC; समय: Cascadia Mono।
about-decoding = वीडियो डिकोडिंग: { $how }।
decoding-hardware = हार्डवेयर ({ $name }), न हो सके तो सॉफ़्टवेयर
decoding-software = सॉफ़्टवेयर ({ $reason })
about-licence = लाइसेंस: GNU Affero General Public License, केवल संस्करण 3।
about-warranty = यह बिना किसी वारंटी के आता है। आप इस लाइसेंस की शर्तों के तहत इसे साझा कर सकते हैं और बदल सकते हैं; इसका पूरा पाठ “लाइसेंस और सूचनाएँ” में है।
about-notices = लाइसेंस और सूचनाएँ…
licences-title = लाइसेंस और सूचनाएँ
licences-intro = MP4 Split N Join का लाइसेंस GNU Affero General Public License, केवल संस्करण 3 है, जिसका पाठ नीचे सबसे पहले है। यह उस लाइसेंस के बाद दिए गए सॉफ़्टवेयर और फ़ॉन्ट से बना है, जिनमें से हर एक का अपना लाइसेंस है।
agents-failed = एजेंट इस विंडो तक नहीं पहुँच सकते

## खोलना, बंद करना और निर्यात

open-title = रिकॉर्डिंग खोलें
open-filter = MP4 रिकॉर्डिंग
open-all = सभी फ़ाइलें
open-failed = रिकॉर्डिंग नहीं खुल सकी
title-joined = जुड़ा हुआ वीडियो - { $product }
close-title = वीडियो बंद करें?
close-text = { $count ->
    [one] V{ $number } का { $count } भाग जोड़ सूची में है। इसे बंद करके उस भाग को जोड़ सूची से हटाएँ?
   *[other] V{ $number } के { $count } भाग जोड़ सूची में हैं। इसे बंद करके उन भागों को जोड़ सूची से हटाएँ?
}
replace-title = फ़ाइलें बदलें?
replace-where = { $count ->
    [one] यह फ़ाइल पहले से { $folder } में है:
   *[other] ये फ़ाइलें पहले से { $folder } में हैं:
}
replace-ask = { $count ->
    [one] इसे बदलें?
   *[other] इन्हें बदलें?
}
export-done = { $count ->
    [one] { $count } फ़ाइल { $folder } में { $seconds } सेकंड में लिखी गई। कुछ भी दोबारा एन्कोड नहीं हुआ।
   *[other] { $count } फ़ाइलें { $folder } में { $seconds } सेकंड में लिखी गईं। कुछ भी दोबारा एन्कोड नहीं हुआ।
}
export-cancelled = निर्यात रद्द हुआ। अधूरी फ़ाइल मिटा दी गई।
export-failed = निर्यात विफल रहा: { $error }

## सत्र

session-export-title = सत्र निर्यात करें
session-import-title = सत्र आयात करें
session-filter = सत्र फ़ाइलें
session-file = { $name } सत्र
session-replace = यह सत्र आयात करने पर खुले वीडियो बंद हो जाएँगे और जोड़ सूची बदल जाएगी। इसे आयात करें?
session-export-failed = सत्र निर्यात नहीं हो सका
session-import-failed = सत्र आयात नहीं हो सका
session-incomplete = सत्र का कुछ हिस्सा छोड़ दिया गया
session-not-found = { $name }: न वहाँ है जहाँ सत्र में लिखा है, न सत्र फ़ाइल के पास।
session-changed = { $name }: यह फ़ाइल सत्र सहेजे जाने के बाद बदल गई है, या अब नहीं खुलती।
session-join-left-out = { $count ->
    [one] जोड़ सूची का { $count } भाग उसके वीडियो के साथ हटा दिया गया।
   *[other] जोड़ सूची के { $count } भाग उनके वीडियो के साथ हटा दिए गए।
}
session-not-session = यह फ़ाइल MP4 Split N Join का सत्र नहीं है।
session-newer = यह सत्र MP4 Split N Join के नए संस्करण ने सहेजा है। इसे खोलने के लिए प्रोग्राम अपडेट करें।
session-unreadable = यह सत्र फ़ाइल पढ़ी नहीं जा सकी: { $reason }

## अपडेट जाँचें

updates-title = अपडेट जाँचें
updates-checking = GitHub से नवीनतम रिलीज़ के बारे में पूछा जा रहा है…
updates-latest = { $version } नवीनतम संस्करण है।
updates-newer = संस्करण { $version } आ गया है; यह { $current } है। इसे इसके रिलीज़ पेज से डाउनलोड करें:
updates-open = MP4 Split N Join { $version }
updates-none = GitHub पर अभी कोई रिलीज़ नहीं है।
updates-failed = GitHub से पूछा नहीं जा सका: { $reason }। हर रिलीज़ रिलीज़ पेज पर है:
updates-releases = रिलीज़

## आकार और समय

size-gb = { $size } GB
size-mb = { $size } MB
size-kb = { $size } KB
ago-now = अभी-अभी
ago-minutes = { $count } मिनट पहले
ago-hours = { $count } घंटे पहले
ago-yesterday = कल
ago-days = { $count } दिन पहले

## खाली विंडो, चित्र और दायाँ कॉलम

drop-title = रिकॉर्डिंग यहाँ छोड़ें
drop-formats = MP4, MOV या M4V। भाग कॉपी होते हैं, कभी दोबारा एन्कोड नहीं होते।
drop-open = रिकॉर्डिंग खोलें…
picture-name = वीडियो का चित्र। चलाने या रोकने के लिए क्लिक करें।
    .touch = वीडियो का चित्र। चलाएँ या रोकें।
picture-join-name = जुड़े हुए वीडियो का चित्र। चलाने या रोकने के लिए क्लिक करें।
    .touch = जुड़े हुए वीडियो का चित्र। चलाएँ या रोकें।
picture-tag = { $name } में { $time }
join-add-hint = दाईं ओर के “जोड़ने के भाग” से भाग डालें
status-folder = फ़ोल्डर में दिखाएँ
status-play-join = फ़ाइल चलाएँ
status-play-split = पहली फ़ाइल चलाएँ
save-to = सहेजने का फ़ोल्डर
save-change = बदलें…
save-change-tip = वह फ़ोल्डर चुनें जिसमें फ़ाइलें लिखी जाती हैं
save-change-name = सहेजने का फ़ोल्डर बदलें
recent-title = हाल की रिकॉर्डिंग
recent-empty = आप जो रिकॉर्डिंग खोलेंगे, वे यहाँ दिखेंगी।
recent-open = { $name } खोलें
recent-missing = जहाँ थी, वहाँ नहीं मिली
recent-opened = { $length } · { $size } · { $ago } खोली गई
column-width-name = दाएँ कॉलम की चौड़ाई
column-width-value = { $percent } प्रतिशत

## चलाना और प्लेहेड हिलाना

play-pause = रोकें (स्पेस)
    .touch = रोकें
play-play = चलाएँ (स्पेस)
    .touch = चलाएँ
second-back = −1 से.
second-back-name = एक सेकंड पीछे (Shift+बायाँ तीर)
    .touch = एक सेकंड पीछे
second-forward = +1 से.
second-forward-name = एक सेकंड आगे (Shift+दायाँ तीर)
    .touch = एक सेकंड आगे
step-back = पिछला फ़्रेम (बायाँ तीर)
    .touch = पिछला फ़्रेम
step-forward = अगला फ़्रेम (दायाँ तीर)
    .touch = अगला फ़्रेम
step-back-keyframe = पिछला कीफ़्रेम (बायाँ तीर)
    .touch = पिछला कीफ़्रेम
step-forward-keyframe = अगला कीफ़्रेम (दायाँ तीर)
    .touch = अगला कीफ़्रेम
step-back-seams = पिछला फ़्रेम, जोड़ बिंदुओं के पार (बायाँ तीर)
    .touch = पिछला फ़्रेम, जोड़ बिंदुओं के पार
jump-split-back = पिछला विभाजन बिंदु (ऊपर तीर)
    .touch = पिछला विभाजन बिंदु
jump-split-back-tip = पिछला विभाजन बिंदु, या शुरुआत (ऊपर तीर)
jump-split-next = अगला विभाजन बिंदु (नीचे तीर)
    .touch = अगला विभाजन बिंदु
jump-split-next-tip = अगला विभाजन बिंदु, या अंत (नीचे तीर)
jump-seam-back = पिछला जोड़ बिंदु (ऊपर तीर)
    .touch = पिछला जोड़ बिंदु
jump-seam-back-tip = पिछला जोड़ बिंदु, या शुरुआत (ऊपर तीर)
jump-seam-next = अगला जोड़ बिंदु (नीचे तीर)
    .touch = अगला जोड़ बिंदु
jump-seam-next-tip = अगला जोड़ बिंदु, या अंत (नीचे तीर)
time-tip = समय लिखें और Enter दबाएँ
time-name = स्थिति
time-join-tip = जुड़े हुए वीडियो का समय लिखें और Enter दबाएँ
time-join-name = जुड़े हुए वीडियो में स्थिति
time-of = कुल { $total }
time-frame = फ़्रेम { $frame }

## टाइमलाइन के नीचे की विवरण पट्टी

span-whole-recording = पूरी रिकॉर्डिंग
span-whole-join = पूरा जुड़ा हुआ वीडियो
span-seconds = { $count ->
    [1] प्लेहेड के आसपास एक सेकंड
    [2] प्लेहेड के आसपास दो सेकंड
    [5] प्लेहेड के आसपास पाँच सेकंड
    [10] प्लेहेड के आसपास दस सेकंड
    [20] प्लेहेड के आसपास बीस सेकंड
    [30] प्लेहेड के आसपास तीस सेकंड
   *[other] प्लेहेड के आसपास { $count } सेकंड
}
span-minutes = { $count ->
    [1] प्लेहेड के आसपास एक मिनट
    [2] प्लेहेड के आसपास दो मिनट
    [5] प्लेहेड के आसपास पाँच मिनट
    [10] प्लेहेड के आसपास दस मिनट
    [20] प्लेहेड के आसपास बीस मिनट
    [30] प्लेहेड के आसपास तीस मिनट
   *[other] प्लेहेड के आसपास { $count } मिनट
}
span-hours = { $count ->
    [1] प्लेहेड के आसपास एक घंटा
    [2] प्लेहेड के आसपास दो घंटे
    [5] प्लेहेड के आसपास पाँच घंटे
    [10] प्लेहेड के आसपास दस घंटे
   *[other] प्लेहेड के आसपास { $count } घंटे
}
legend-playhead = प्लेहेड
legend-keyframe = कीफ़्रेम
legend-split = विभाजन
legend-seam = जोड़ बिंदु
detail-name = { $span }: प्लेहेड खिसकाने के लिए क्लिक करें या खींचें। माउस व्हील से कम या ज़्यादा समय देखें।
    .touch = { $span }
detail-join = जुड़े हुए वीडियो में { $span }
mark-split = विभाजन { $time }
mark-seam = जोड़ बिंदु { $time }

## विभाजन का मोड

cut-at = कहाँ काटें
cut-exact = सटीक फ़्रेम
cut-keyframe = कीफ़्रेम
split-here = यहाँ विभाजित करें
split-here-name = यहाँ विभाजित करें (S)
    .touch = यहाँ विभाजित करें
split-here-tip = दिखाए गए फ़्रेम पर विभाजित करें (S)
split-title = विभाजित भाग
split-count = { $points ->
    [one] { $parts } भाग · { $points } विभाजन बिंदु
   *[other] { $parts } भाग · { $points } विभाजन बिंदु
}
split-none = अभी कोई विभाजन बिंदु नहीं
split-keeping = { $kept ->
    [one] { $kept } रखा गया · { $length } · लगभग { $size }
   *[other] { $kept } रखे गए · { $length } · लगभग { $size }
}
split-help = किसी फ़्रेम पर जाएँ और “यहाँ विभाजित करें” (S) दबाएँ। हर विभाजन से एक भाग जुड़ता है। हर भाग के लिए “रखें” या “छोड़ें” चुनें।
    .touch = किसी फ़्रेम पर जाएँ और “यहाँ विभाजित करें” दबाएँ। हर विभाजन से एक भाग जुड़ता है। हर भाग के लिए “रखें” या “छोड़ें” चुनें।
split-chooser-name = V{ $number } के विभाजित भाग; दूसरा वीडियो चुनें
chooser-none = कोई विभाजन बिंदु नहीं
chooser-parts = { $kept ->
    [one] { $parts } भाग, { $kept } रखा गया
   *[other] { $parts } भाग, { $kept } रखे गए
}
part-skipped = छोड़ा गया
part-written = लिखा गया
part-writing = { $percent } % लिखा जा रहा है
part-waiting = प्रतीक्षा में
part-tag = भाग { $n }
part-name = भाग { $n }, { $span }: इसकी शुरुआत पर जाएँ
time-span = { $from } से { $to } तक
part-keep-name = भाग { $n } रखें (प्लेहेड वाले भाग के लिए K)
    .touch = भाग { $n } रखें
part-kept-name = भाग { $n }, रखा गया
part-skipped-name = भाग { $n }, छोड़ा गया
keep = रखें
skip = छोड़ें
parts-remove-after = इस भाग के बाद का विभाजन हटाएँ
parts-remove-before = इस भाग से पहले का विभाजन हटाएँ
parts-remove-all = सभी विभाजन बिंदु हटाएँ
exists-lead = { $count ->
    [one] { $count } फ़ाइल पहले से मौजूद है:
   *[other] { $count } फ़ाइलें पहले से मौजूद हैं:
}
exists-more = { $first }, { $second } और { $more } अन्य
exists-ask = { $count ->
    [one] निर्यात करते समय इसे बदलने से पहले आपसे पूछा जाएगा।
   *[other] निर्यात करते समय इन्हें बदलने से पहले आपसे पूछा जाएगा।
}
timeline-whole = पूरी रिकॉर्डिंग, V{ $number }
timeline-drag = प्लेहेड खिसकाने के लिए खींचें
timeline-parts-drag = { $parts } भाग · प्लेहेड खिसकाने के लिए खींचें
timeline-view = { $span }: नीचे की पट्टी जो दिखाती है
timeline-frames = { $length } · { $frames } फ़्रेम
timeline-here = { $time } · फ़्रेम { $frame }
timeline-value = { $time }, फ़्रेम { $frame }
name-value = { $what }: { $value }
timeline-position = रिकॉर्डिंग में स्थिति

## जोड़ने का मोड

join-title = जोड़ने के भाग
join-count = { $videos } वीडियो से { $parts } भाग
join-bar-empty = खाली: इसे खोलें और खुले वीडियो के भाग डालें
join-bar-name = जोड़ने के भाग: जोड़ने का मोड खोलें (J)
    .touch = जोड़ने के भाग: जोड़ने का मोड खोलें
split-bar-name = विभाजित भाग: V{ $number } के लिए विभाजन मोड में लौटें (J)
    .touch = विभाजित भाग: V{ $number } के लिए विभाजन मोड में लौटें
join-nothing = अभी कुछ नहीं डाला गया
join-summary = { $length } · लगभग { $size }
join-in-order = जोड़ सूची में, क्रम से
join-empty-help = अभी कुछ नहीं। “भाग डालें” के नीचे हर बटन उस भाग को जोड़ सूची के अंत में डालता है।
join-add-parts = भाग डालें
join-retimed = { $rate } fps: { $speed }× गति, बिना आवाज़
join-mismatch-note = { $why } इसे जोड़ने के लिए दोबारा एन्कोड करना पड़ेगा, इसलिए निर्यात इसके हटने तक रुका रहता है।
join-one = अभी एक भाग: { $format }। आप जो भाग डालें, उन्हें दोबारा एन्कोड किए बिना जुड़ने के लिए इससे मेल खाना चाहिए।
join-match = { $count ->
    [2] दोनों भाग मेल खाते हैं: { $format }। दोबारा एन्कोड किए बिना जुड़ते हैं।
   *[other] सभी { $count } भाग मेल खाते हैं: { $format }। दोबारा एन्कोड किए बिना जुड़ते हैं।
}
join-rate-title = जुड़े हुए वीडियो की फ़्रेम दर
rate-lowest = सबसे कम, { $rate }
rate-highest = सबसे ज़्यादा, { $rate }
rate-custom = कस्टम…
rate-custom-name = कस्टम फ़्रेम दर, फ़्रेम प्रति सेकंड
unit-fps = fps
join-retime-lead = { $count ->
    [2] दोनों भाग दोबारा एन्कोड किए बिना जुड़ते हैं: { $format }।
   *[other] सभी { $count } भाग दोबारा एन्कोड किए बिना जुड़ते हैं: { $format }।
}
join-retime-group = { $count ->
    [one] { $list } { $rate } fps पर रिकॉर्ड हुआ था: { $target } पर हर फ़्रेम रहता है और यह { $speed }× गति से, अपनी आवाज़ के बिना चलता है।
   *[other] { $list } { $rate } fps पर रिकॉर्ड हुए थे: { $target } पर हर फ़्रेम रहता है और ये { $speed }× गति से, अपनी आवाज़ के बिना चलते हैं।
}
tape-word = सूचना
tape-hide = यह सूचना छिपाएँ
tape-rates = { $which ->
    [lowest] वीडियो में अलग-अलग फ़्रेम दरें मिलीं, सबसे कम का उपयोग होगा: { $rate } fps
    [highest] वीडियो में अलग-अलग फ़्रेम दरें मिलीं, सबसे ज़्यादा का उपयोग होगा: { $rate } fps
   *[custom] वीडियो में अलग-अलग फ़्रेम दरें मिलीं, कस्टम दर का उपयोग होगा: { $rate } fps
}
tape-rates-action = फ़्रेम दर चुनें
tape-mismatch = { $count ->
    [one] { $list } बाकी भागों से मेल नहीं खाता: निर्यात के लिए इसे हटाएँ
   *[other] { $list } बाकी भागों से मेल नहीं खाते: निर्यात के लिए इन्हें हटाएँ
}
tape-show = { $name } को जोड़ने के भाग में दिखाएँ
join-row-name = { $label }, { $length }: जुड़े हुए वीडियो में इस पर जाएँ
join-row-facts = { $width } × { $height } · { $rate } fps
join-row-remove-name = { $label } को जोड़ सूची से हटाएँ
join-row-remove-tip = जोड़ सूची से हटाएँ (प्लेहेड वाले भाग के लिए Delete)
join-menu-remove = जोड़ सूची से हटाएँ
join-menu-remove-before = इससे पहले के भाग हटाएँ
join-menu-remove-after = इसके बाद के भाग हटाएँ
join-menu-remove-all = जोड़ सूची से सभी भाग हटाएँ
add-name = { $label } डालें, { $length }
add-name-skipped = { $label } डालें, { $length }, विभाजित भाग में छोड़ा गया
add-name-used = { $label } डालें, { $length }, पहले से जोड़ सूची में है
add-skipped-tip = { $label } को “विभाजित भाग” में छोड़ा गया है। इसे जोड़ने के लिए वहाँ “रखें” चुनें।
join-earlier-name = { $label } को पहले ले जाएँ (Alt+बायाँ तीर)
    .touch = { $label } को पहले ले जाएँ
join-later-name = { $label } को बाद में ले जाएँ (Alt+दायाँ तीर)
    .touch = { $label } को बाद में ले जाएँ
join-earlier-tip = एक जगह पहले (Alt+बायाँ तीर)
join-later-tip = एक जगह बाद में (Alt+दायाँ तीर)
join-selected = चुना गया
join-remove = हटाएँ
join-remove-name = { $label } को जोड़ सूची से हटाएँ (Delete)
    .touch = { $label } को जोड़ सूची से हटाएँ
join-remove-tip = प्लेहेड वाले भाग को जोड़ सूची से हटाएँ (Delete)
join-what-empty = जुड़ा हुआ वीडियो · अभी कुछ नहीं डाला गया
join-what = जुड़ा हुआ वीडियो · { $count } भाग · { $length }
join-held = खींचते समय: व्हील से टाइमलाइन स्क्रॉल करें। Esc से भाग वापस रखें
    .touch = खींचते समय
zoom-in-tip = ज़ूम इन (माउस व्हील आगे की ओर)
    .touch = ज़ूम इन
zoom-fit = फ़िट
zoom-fit-tip = जुड़े वीडियो की पूरी टाइमलाइन दिखाएँ
zoom-out-tip = ज़ूम आउट (माउस व्हील अपनी ओर)
    .touch = ज़ूम आउट
zoom-hint = व्हील से ज़ूम करें। क्रम बदलने के लिए भाग खींचें
    .touch = क्रम बदलने के लिए भाग खींचें
join-timeline-name = जुड़े वीडियो की टाइमलाइन: प्लेहेड खिसकाने के लिए क्लिक करें। क्रम बदलने के लिए भाग खींचें।
    .touch = जुड़े वीडियो की टाइमलाइन
join-timeline = जुड़े वीडियो की टाइमलाइन
join-scroll = जुड़े वीडियो की टाइमलाइन स्क्रॉल करें
join-view = जुड़े वीडियो की टाइमलाइन का दिख रहा हिस्सा
block-at = V{ $video } में { $time }
block-to = V{ $video } में { $time } तक
block-from = V{ $video } में { $time } से

## रिकॉर्डिंग किस तरह की है, और कोई भाग बाकी भागों से क्यों नहीं जुड़ता

codec-other = कोई दूसरा कोडेक
sound = { $codec } { $rate } kHz { $channels }
sound-mono = मोनो
sound-stereo = स्टीरियो
sound-channels = { $count } चैनल
format-fps = { $rate } fps
without-video = बिना वीडियो
without-sound = बिना आवाज़
mismatch-settings = { $name } बाकी भागों से अलग { $codec } सेटिंग से रिकॉर्ड हुआ था।
mismatch-settings-video = { $name } बाकी भागों से अलग वीडियो सेटिंग से रिकॉर्ड हुआ था।
mismatch-facts = { $name } { $it } है; बाकी भाग { $them } हैं।
mismatch-rate = केवल H.264 वीडियो अलग-अलग फ़्रेम दरों पर जुड़ते हैं।

## कोई फ़ाइल क्यों नहीं खुलती, या निर्यात क्यों विफल होता है

error-no-video = { $file }: इस फ़ाइल में वीडियो नहीं है।
error-no-frames = { $file }: वीडियो ट्रैक में कोई फ़्रेम नहीं है।
error-nothing-to-copy = इस फ़ाइल में कॉपी करने के लिए ऑडियो या वीडियो नहीं है।
error-file-nothing-to-copy = { $file }: इस फ़ाइल में कॉपी करने के लिए ऑडियो या वीडियो नहीं है।
error-nothing-to-join = जोड़ने के लिए कुछ नहीं है।
error-no-video-to-retime = दूसरी फ़्रेम दर पर चलाने के लिए कोई वीडियो नहीं है।
error-format-changes-in-the-part = कोई ट्रैक इस भाग के बीच में फ़ॉर्मैट बदलता है; यह समर्थित नहीं है
error-format-changes-in-a-part = कोई ट्रैक किसी भाग के बीच में फ़ॉर्मैट बदलता है; यह समर्थित नहीं है
error-offset = कंपोज़िशन ऑफ़सेट सीमा से बाहर
error-no-folder = प्रोग्राम का फ़ोल्डर पता नहीं है
