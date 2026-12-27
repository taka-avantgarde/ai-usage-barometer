🇬🇧 [English](README.md) · 🇯🇵 [日本語](README.ja.md) · 🇪🇸 [Español](README.es.md) · 🇸🇦 العربية · 🇫🇷 [Français](README.fr.md) · 🇩🇪 [Deutsch](README.de.md) · 🇨🇳 [简体中文](README.zh.md) · 🇰🇷 [한국어](README.ko.md) · 🇧🇷 [Português](README.pt.md) · 🇳🇱 [Nederlands](README.nl.md) · 🇮🇹 [Italiano](README.it.md) · 🇻🇳 [Tiếng Việt](README.vi.md) · 🇮🇩 [Bahasa Indonesia](README.id.md) · 🇹🇭 [ไทย](README.th.md)

# 🎚️ AI Usage Barometer

**تابع استهلاك Claude و Codex و Gemini جنبًا إلى جنب في الوقت الفعلي عبر 3 أماكن في Mac: شريط القوائم، أيقونة Dock، والشريط العائم.**

| خدمة الذكاء الاصطناعي | اللون | المصادر المدعومة |
|:---|:---|:---|
| **Claude** | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | Claude Code (واجهة OAuth وسلسلة المفاتيح) |
| **Codex** | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | سطر أوامر Codex ورموز الويب (`5h` و `1w`) |
| **Gemini** | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` | Google Antigravity Desktop و IDE (`5h` و `1w`) |

<img src="assets/hero.svg" alt="AI Usage Barometer في شريط القوائم وأيقونة Dock وشريط عائم" width="725">

## ⚡ التثبيت — الصق هذا السطر في الطرفية

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

هذا هو التطبيق. بلا Homebrew وبلا Xcode. يتطلب macOS 13 أو أحدث. في أول تشغيل يسألك أين يريد أن يستقر — شريط القوائم أو أيقونة Dock أو شريط عائم — ويمكنك تغيير ذلك من قائمته في أي وقت.

Windows (PowerShell — Windows 10/11، ملف `.exe` أصلي واحد، شريط النظام / شريط المهام / الشريط العائم):

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install.ps1 | iex
```

## عنصر واحد في شريط القوائم

يتشارك Claude و Codex و Gemini عنصرًا واحدًا يفصل بينهما خط رفيع. الأشرطة على نمط البطارية: **الجزء الممتلئ هو السعة المتبقية**، والذيل المنقّط هو ما استُهلك. النسب المئوية تمثل المتبقي أيضًا.

```text
5h ███░·  1w ██░░·  │  5h ████·  1w ███░·  │  5h ████·  1w ███░·
└──── Claude ────┘     └───── Codex ─────┘     └──── Gemini ────┘
```

يُرسم شريط القوائم كصورة متجهية ليحتفظ كل خدمة بلونها داخل عنصر واحد. وإن تعذّر ذلك يُستخدم نص عادي تلقائيًا.

تستخدم اللوحات الثلاث ألوانًا مشبعة وعالية التباين: يستخدم Claude البرتقالي، و Codex السماوي، و Gemini الأخضر الزمردي. عند بقاء 11–30% يمتزج لون التحذير بالبرتقالي، وعند بقاء 10% أو أقل يمتزج اللون الحرج بالأحمر الزاهي. يحتفظ Codex بالأزرق في كلا المزيجين:

| المرحلة | الاستهلاك | Claude | Codex | Gemini |
|---|---:|---|---|---|
| عادي | 0–69% مستهلك | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` |
| تحذير | 70–89% مستهلك | ![#B65A1E](assets/colors/claude-warning.svg) `#B65A1E` | ![#52768A](assets/colors/codex-warning.svg) `#52768A` | ![#5E7B3A](assets/colors/gemini-warning.svg) `#5E7B3A` |
| حرج | 90–100% مستهلك | ![#C52E22](assets/colors/claude-critical.svg) `#C52E22` | ![#783F78](assets/colors/codex-critical.svg) `#783F78` | ![#8C3B5A](assets/colors/gemini-critical.svg) `#8C3B5A` |

## الإعدادات

افتح القائمة واختر **⚙ Display settings**. تبقى لوحة الإعدادات مفتوحة مع مفاتيح تبديل بأسلوب macOS/iOS وزر **Save**، لتغيير عدة خيارات متتالية من دون أن تُغلق بعد كل نقرة.

واجهة التطبيق باللغة الإنجليزية فقط، بينما تظل وثائق GitHub هذه متاحة بـ14 لغة.

| الإعداد | الأثر |
|---|---|
| **Claude** (`ON` / `OFF`) | إظهار أو إخفاء Claude بالكامل (ينطبق على `5h` و `1w`) |
| **Claude `5h`** + **`%`** | إظهار أو إخفاء نافذة 5 ساعات ونسبتها المئوية |
| **Claude `1w`** + **`%`** | إظهار أو إخفاء نافذة أسبوع واحد (7d) ونسبتها المئوية |
| **Codex** (`ON` / `OFF`) | إظهار أو إخفاء Codex بالكامل (ينطبق على `5h` و `1w`) |
| **Codex `5h`** + **`%`** | إظهار أو إخفاء نافذة 5 ساعات (Codex 5h) ونسبتها المئوية |
| **Codex `1w`** + **`%`** | إظهار أو إخفاء نافذة أسبوع واحد (Codex 7d) ونسبتها المئوية |
| **Gemini** (`ON` / `OFF`) | إظهار أو إخفاء Gemini بالكامل (ينطبق على `5h` و `1w`) |
| **Gemini `5h`** + **`%`** | إظهار أو إخفاء نافذة 5 ساعات (`5h`) ونسبتها المئوية |
| **Gemini `1w`** + **`%`** | إظهار أو إخفاء نافذة أسبوع واحد (`1w` / 7d) ونسبتها المئوية |
| **الموضع** (`Menu bar` / `Dock icon` / `Floating bar`) | اختر أي مزيج من مواضع العرض الثلاثة |
| **فاصل التحديث** (`1m` / `3m` / `5m`) | دقيقة واحدة أو 3 دقائق أو 5 دقائق |

تُعرض النوافذ دائمًا بالترتيب **`5h` ← `1w`**. يؤدي إيقاف الخدمة الرئيسية (`Claude` أو `Codex` أو `Gemini`) إلى إيقاف نافذتي `5h` و `1w` وتعليق التحديث؛ كما يؤدي النقر على **Save** أو **Refresh now** إلى تجاوز الذاكرة المؤقتة فورًا (`--force`) لقراءة حية. تُحفظ الإعدادات في `~/.cache/claude-codex-bar/` وتبقى بعد التحديث.

يتحقق التطبيق من GitHub Releases تلقائيًا كل 15 دقيقة ويتم التحديث في الخلفية عند نشر إصدار جديد.

## التطبيق — اختر مكانه

شريط القوائم ليس متاحًا دائمًا. على بعض أجهزة Mac يوضع عنصر الحالة خارج الشاشة
ولا يُرسم أبدًا، وبجوار النتوء قد لا تكون هناك مساحة أصلًا. يضع التطبيق المقاييس
نفسها في المكان الذي تختاره.

| المكان | الوصف |
|---|---|
| **شريط القوائم** | عنصر حالة خاص بالتطبيق، في سطر واحد |
| **أيقونة Dock** | تتحول أيقونة Dock نفسها إلى مقياس. لا تستهلك أي مساحة من الشاشة |
| **شريط عائم** | شريط صغير يبقى في المقدمة دائمًا. اسحبه إلى أي مكان |

الثلاثة مستقلة، فاختر أي تركيبة. انقر بالزر الأيمن على الشريط أو على أيقونة
Dock أو على عنصر شريط القوائم لفتح الإعدادات: تشغيل كل خدمة أو إيقافها،
النِّسب المئوية، مكان العرض، و **Details…** للوحة التي تعرض أوقات التجديد.

إيقاف أي مقياس يعيد المساحة: يتقلّص العنصر ليطابق ما تبقّى، ويستفيد شريط القوائم من الفارق.

السهم البرتقالي يعني أن هناك تحديثًا بانتظارك، و **Update to vX.Y.Z** في القائمة نفسها يثبّته في مكانه.

سطر واحد، ودون حاجة إلى Xcode. نظام macOS 13 أو أحدث.

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

التطبيق موقَّع ومُوثَّق من Apple، لذا يفتح مباشرة بعد التنزيل، بلا تحذير وبلا نقر بالزر الأيمن.

أو شغّله من المصدر، وهذا يتطلب Xcode:

```bash
git clone https://github.com/taka-avantgarde/ai-usage-barometer.git
cd ai-usage-barometer/app && swift run
```

## مصادر البيانات

تُقرأ بيانات **Claude** من نقطة OAuth `api.anthropic.com/api/oauth/usage` باستخدام الرمز الذي يحفظه Claude Code في سلسلة مفاتيح macOS (`Claude Code-credentials`، وإلا `~/.claude/.credentials.json`). لا يُكتب شيء في أي منهما، ولا يغادر الرمز جهازك إلا في الطلب المرسل إلى Anthropic. عند أول تشغيل اختر **السماح دائمًا**.

تُخزَّن النتائج مؤقتًا طوال الفاصل، فلا تُستدعى النقطة أكثر من مرة واحدة لكل فاصل. وإذا فشل التحديث تبقى آخر قراءة صحيحة معروضة.

يتم قراءة **Codex** من المساعد المحلي `codex-usage.sh` في `.ai-usage-barometer/`. يتتبع كلاً من نافذتي `5h` و `1w` (`7d`) بالترتيب `5h → 1w` دائمًا (حتى في حال عدم استهلاك نافذة الـ 5 ساعات بعد).

يتم قراءة **Gemini** من المساعد المحلي `gemini-usage.sh` المرفق مع التطبيق. يدعم كلاً من Antigravity 2.x Desktop (`~/.gemini/antigravity/daemon/*.json`) و Antigravity IDE (نماذج Gemini 4 و 3.8)، ويقرأ نافذتي `5h` و `1w` محليًا بأمان عبر Connect RPC (`RetrieveUserQuotaSummary` / `GetUserStatus`) و SQLite (`state.vscdb`) والذاكرة المؤقتة الذرية، دون إجراء مكالمات API خارجية أو كتابة بيانات اعتماد.

## حل المشكلات

**يظهر تحذير Claude.** افتح القائمة المنسدلة لمعرفة السبب. تعني رسالة *Sign in to Claude Code again* أن رمز OAuth قد انتهت صلاحيته — أعد المصادقة عبر أداة سطر أوامر Claude Code أو إضافة بيئة التطوير. **هذا ليس تطبيق Claude لسطح المكتب**: تسجيل الدخول في Claude.app لا يجدّد هذا الرمز. أما *Rate limited* فتُحل تلقائيًا؛ ينتظر التطبيق 15 دقيقة ويعرض الوقت المتبقي.

**يظهر تحذير Codex.** المساعد مفقود أو لم يُنتج Codex بيانات بعد. أعد تشغيل المثبّت ثم استخدم Codex CLI مرة واحدة.

**يعرض Gemini تحذيرًا.** لم يتم تشغيل Antigravity بعد أو أن المساعد المحلي ينتظر البيانات. شغّل Antigravity Desktop أو Antigravity IDE.

**تختلف الألوان بين شريط القوائم والقائمة المنسدلة.** قد يعامل macOS شريط القوائم الشفاف كفاتح بينما القوائم داكنة. يرسم التطبيق مقاييس Retina 2x فائقة الوضوح على خلفية داكنة `#20252B` للحفاظ على ثبات الألوان على جميع الخلفيات.

## إزالة التثبيت

```bash
curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.sh | bash
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.ps1 | iex
```

## الترخيص

[MIT](LICENSE) © 2026 Takayuki Miyano · Atlas Associates Inc.
