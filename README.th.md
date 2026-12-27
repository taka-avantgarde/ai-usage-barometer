🇬🇧 [English](README.md) · 🇯🇵 [日本語](README.ja.md) · 🇪🇸 [Español](README.es.md) · 🇸🇦 [العربية](README.ar.md) · 🇫🇷 [Français](README.fr.md) · 🇩🇪 [Deutsch](README.de.md) · 🇨🇳 [简体中文](README.zh.md) · 🇰🇷 [한국어](README.ko.md) · 🇧🇷 [Português](README.pt.md) · 🇳🇱 [Nederlands](README.nl.md) · 🇮🇹 [Italiano](README.it.md) · 🇻🇳 [Tiếng Việt](README.vi.md) · 🇮🇩 [Bahasa Indonesia](README.id.md) · 🇹🇭 ไทย

# 🎚️ AI Usage Barometer

**ดูปริมาณการใช้งาน Claude, Codex และ Gemini ได้ในพริบตาแบบเรียลไทม์บน 3 พื้นที่ของ Mac: แถบเมนู ไอคอน Dock และแถบลอย**

| บริการ AI | สี | แหล่งข้อมูลที่รองรับ |
|:---|:---|:---|
| **Claude** | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | Claude Code (API การใช้งาน OAuth และ Keychain) |
| **Codex** | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | Codex CLI และเว็บโทเค็น (`5h` & `1w`) |
| **Gemini** | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` | Google Antigravity Desktop & IDE (`5h` & `1w`) |

<img src="assets/hero.svg" alt="AI Usage Barometer บนแถบเมนู ไอคอน Dock และแถบลอย" width="725">

## ⚡ การติดตั้ง — วางบรรทัดเดียวนี้ใน Terminal

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

นั่นคือแอป ไม่ต้องมี Homebrew ไม่ต้องมี Xcode ใช้ได้กับ macOS 13 ขึ้นไป เมื่อเปิดครั้งแรกจะถามว่าจะให้อยู่ตรงไหน — แถบเมนู ไอคอน Dock หรือแถบลอย — และเปลี่ยนใจได้ทุกเมื่อจากเมนูของมันเอง

Windows (PowerShell — Windows 10/11, `.exe` เนทีฟไฟล์เดียว, ซิสเต็มเทรย์ / แถบงาน / แถบลอย):

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install.ps1 | iex
```

## รายการเดียวบนแถบเมนู

Claude, Codex และ Gemini ใช้รายการเดียวร่วมกัน คั่นด้วยเส้นบาง แถบเป็นแบบแบตเตอรี่: **ส่วนที่เติมคือปริมาณคงเหลือ** ส่วนที่เป็นจุดคือที่ใช้ไปแล้ว เปอร์เซ็นต์ก็คือส่วนที่เหลือเช่นกัน

```text
5h ███░·  1w ██░░·  │  5h ████·  1w ███░·  │  5h ████·  1w ███░·
└──── Claude ────┘     └───── Codex ─────┘     └──── Gemini ────┘
```

แถบเมนูวาดโดยตรงที่ความละเอียด Retina (2x) เพื่อให้แต่ละบริการคงสีของตนไว้ในรายการเดียว

ทั้งสามพาเลตใช้สีอิ่มตัวและมีคอนทราสต์สูง: Claude ใช้สีส้ม, Codex ใช้สีไซแอน และ Gemini ใช้สีเขียวมรกต
เมื่อเหลือ 11–30% สีเตือนจะผสมสีส้มหรือเขียวมอส และเมื่อเหลือ 10% หรือน้อยกว่า
สีวิกฤตจะผสมสีแดงสดหรือสีทับทิม โดย Codex ยังคงส่วนผสมสีน้ำเงินที่ชัดเจนในทั้งสองระดับ:

| ระดับ | ใช้ไป | Claude | Codex | Gemini |
|---|---:|---|---|---|
| ปกติ | 0–69% ใช้ไป | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` |
| เตือน | 70–89% ใช้ไป | ![#B65A1E](assets/colors/claude-warning.svg) `#B65A1E` | ![#52768A](assets/colors/codex-warning.svg) `#52768A` | ![#5E7B3A](assets/colors/gemini-warning.svg) `#5E7B3A` |
| วิกฤต | 90–100% ใช้ไป | ![#C52E22](assets/colors/claude-critical.svg) `#C52E22` | ![#783F78](assets/colors/codex-critical.svg) `#783F78` | ![#8C3B5A](assets/colors/gemini-critical.svg) `#8C3B5A` |

## การตั้งค่า

คลิกที่แถบแล้วเลือก **⚙ Display settings** แผงการตั้งค่าจะเปิดค้างไว้ เพื่อให้เปลี่ยนหลายตัวเลือกต่อเนื่องได้โดยไม่ต้องเปิดใหม่หลังทุกครั้ง การกด **Save** จะมีผลทันที (0ms) และ **Refresh now** จะข้ามแคชในเครื่อง (`--force`) เพื่อดึงโควตาสดทันที

หน้าจอของแอปแสดงเป็นภาษาอังกฤษเท่านั้น ส่วนเอกสาร GitHub นี้ยังคงมีให้ใช้งานใน 14 ภาษา

| การตั้งค่า | ผล |
|---|---|
| **Claude** (`ON` / `OFF`) | แสดงหรือซ่อน Claude ทั้งหมด (มีผลกับทั้ง `5h` และ `1w`) |
| **Claude `5h`** + **`%`** | แสดงหรือซ่อนหน้าต่าง 5 ชั่วโมงและเปอร์เซ็นต์ |
| **Claude `1w`** + **`%`** | แสดงหรือซ่อนหน้าต่าง 1 สัปดาห์ (7d) และเปอร์เซ็นต์ |
| **Codex** (`ON` / `OFF`) | แสดงหรือซ่อน Codex ทั้งหมด (มีผลกับทั้ง `5h` และ `1w`) |
| **Codex `5h`** + **`%`** | แสดงหรือซ่อนหน้าต่าง 5 ชั่วโมง (Codex 5h) และเปอร์เซ็นต์ |
| **Codex `1w`** + **`%`** | แสดงหรือซ่อนหน้าต่าง 1 สัปดาห์ (Codex 7d) และเปอร์เซ็นต์ |
| **Gemini** (`ON` / `OFF`) | แสดงหรือซ่อน Gemini ทั้งหมด (มีผลกับทั้ง `5h` และ `1w`) |
| **Gemini `5h`** + **`%`** | แสดงหรือซ่อนหน้าต่าง 5 ชั่วโมง (`5h`) และเปอร์เซ็นต์ |
| **Gemini `1w`** + **`%`** | แสดงหรือซ่อนหน้าต่าง 1 สัปดาห์ (`1w` / 7d) และเปอร์เซ็นต์ |
| **ตำแหน่งการแสดงผล** (`Menu bar` / `Dock icon` / `Floating bar`) | เลือกการผสมผสานของตำแหน่งการแสดงผลทั้งสามตำแหน่ง |
| **ช่วงเวลาการรีเฟรช** (`1m` / `3m` / `5m`) | 1 นาที, 3 นาที หรือ 5 นาที |

เมื่อซ่อนมาตรวัดทั้งหมด รายการกลาง `AI …` จะยังคงอยู่เพื่อเปิดการตั้งค่า สีพิจารณาจากแถบที่แสดงอยู่จริงเท่านั้น การตั้งค่าเก็บที่ `~/.cache/claude-codex-bar/` และคงอยู่หลังอัปเดต

เมื่อปิด Claude, Codex หรือ Gemini ระบบจะหยุดอัปเดตข้อมูลของบริการนั้น การตั้งค่า `5h`, `1w` และเปอร์เซ็นต์ยังคงแสดงแบบจางและล็อกไว้ และจะคืนค่าเดิมเมื่อเปิดบริการอีกครั้ง

หากยกเลิกการเลือกทั้งช่วง `5h` และ `1w` ของบริการใด บริการและข้อผิดพลาดของบริการนั้นจะถูกซ่อนทั้งหมด และจะไม่มีการเรียกแหล่งข้อมูล

แอปจะตรวจสอบ GitHub Releases โดยอัตโนมัติทุก 15 นาที และอัปเดตในเบื้องหลัง (Universal Binary สำหรับทั้ง Apple Silicon และ Intel Mac) เมื่อมีการเผยแพร่เวอร์ชันใหม่

## แอป — เลือกได้ว่าจะให้อยู่ตรงไหน

แถบเมนูไม่ได้ใช้ได้เสมอไป บน Mac บางเครื่องรายการสถานะถูกวางไว้นอกจอและไม่ถูกวาดเลย
ส่วนข้าง ๆ รอยบากก็อาจไม่มีที่ว่างเลยจริง ๆ แอปจะวางมาตรวัดชุดเดียวกันนี้ไว้ในที่ที่คุณเลือก

| ตำแหน่ง | คืออะไร |
|---|---|
| **แถบเมนู** | รายการสถานะของแอปเอง แสดงบรรทัดเดียว |
| **ไอคอน Dock** | ตัวไอคอน Dock กลายเป็นมาตรวัด ไม่กินพื้นที่จอเลย |
| **แถบลอย** | แถบเล็ก ๆ ที่อยู่หน้าสุดเสมอ ลากไปวางตรงไหนก็ได้ |

ทั้งสามแบบเป็นอิสระต่อกัน เปิดผสมกันได้ตามต้องการ คลิกขวาที่แถบ ที่ไอคอน Dock
หรือที่รายการบนแถบเมนู เพื่อเปิดการตั้งค่า ได้แก่ เปิดปิดแต่ละบริการ เปอร์เซ็นต์
ตำแหน่งที่แสดง และ **Details…** สำหรับแผงที่มีเวลาคืนสภาพ

ปิดมาตรวัดตัวไหนก็ได้ความกว้างคืนมา รายการจะหดลงให้พอดีกับสิ่งที่เหลือ ส่วนที่ว่างจึงกลับไปเป็นของแถบเมนู

ลูกศรสีส้มหมายถึงมีอัปเดตรออยู่ เลือก **Update to vX.Y.Z** ในเมนูเดียวกันเพื่อติดตั้งทันที

บรรทัดเดียวจบ ไม่ต้องมี Xcode ใช้ได้กับ macOS 13 ขึ้นไป

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

แอปผ่านการเซ็นรับรองและ notarize จาก Apple แล้ว จึงดาวน์โหลดมาเปิดได้ทันที ไม่มีคำเตือนและไม่ต้องคลิกขวา

หรือจะรันจากซอร์สก็ได้ วิธีนี้ต้องมี Xcode:

```bash
git clone https://github.com/taka-avantgarde/ai-usage-barometer.git
cd ai-usage-barometer/app && swift run
```

## แหล่งข้อมูล

**Claude** อ่านจากปลายทาง OAuth `api.anthropic.com/api/oauth/usage` โดยใช้โทเคนที่ Claude Code เก็บไว้แล้วใน Keychain ของ macOS (`Claude Code-credentials` หรือ `~/.claude/.credentials.json`) ไม่มีการเขียนลงทั้งสองที่ และโทเคนจะออกจากเครื่องเฉพาะในคำขอไปยัง Anthropic เมื่อรันครั้งแรกให้เลือก **อนุญาตเสมอ**

ผลลัพธ์ถูกแคชไว้ตลอดช่วงการรีเฟรช จึงเรียกปลายทางมากที่สุดหนึ่งครั้งต่อช่วง หากรีเฟรชล้มเหลว ค่าที่ถูกต้องล่าสุดจะยังคงแสดงอยู่

**Codex** อ่านจากตัวช่วยภายในเครื่อง `codex-usage.sh` ใน `.ai-usage-barometer/` โดยจะติดตามทั้งหน้าต่าง `5h` และ `1w` (`7d`) ตามลำดับ `5h → 1w` เสมอ (แม้ว่าหน้าต่าง 5 ชั่วโมงจะยังไม่ได้ถูกใช้งานก็ตาม)

**Gemini** อ่านจากตัวช่วยภายในเครื่อง `gemini-usage.sh` ที่มาพร้อมกับแอป รองรับทั้ง Antigravity Desktop App 2.x (`~/.gemini/antigravity/daemon/*.json`) และ Antigravity IDE (รวมถึง Gemini 4 และ Gemini 3.8) โดยอ่านหน้าต่าง `5h` และ `1w` ตามลำดับ `5h → 1w` อย่างปลอดภัยผ่าน Connect RPC (`RetrieveUserQuotaSummary` / `GetUserStatus`), SQLite (`state.vscdb`) และแคชแบบอะตอมมิกสำรอง โดยไม่ต้องเรียก API ภายนอกหรือเขียนข้อมูลรับรอง

## การแก้ปัญหา

**มีคำเตือนของ Claude** — เปิดเมนูแบบเลื่อนลงเพื่อดูสาเหตุ *Sign in to Claude Code again* หมายความว่าโทเคน OAuth หมดอายุแล้ว ให้เข้าสู่ระบบใหม่ผ่าน Claude Code CLI หรือส่วนขยาย IDE **นี่ไม่ใช่แอปเดสก์ท็อป Claude**: การเข้าสู่ระบบใน Claude.app จะไม่ต่ออายุโทเคนนี้ *Rate limited* จะหายไปเองเมื่อเวลาผ่านไป แอปจะรอ 15 นาทีและแสดงเวลาที่เหลือ

**มีคำเตือนของ Codex** — ไม่มีตัวช่วยหรือ Codex ยังไม่ได้สร้างข้อมูล ให้รันตัวติดตั้งอีกครั้งแล้วใช้ Codex CLI หนึ่งครั้ง

**Gemini แสดงคำเตือน** — ยังไม่ได้เปิด Antigravity หรือตัวช่วยในเครื่องกำลังรอข้อมูล ให้เปิด Antigravity Desktop หรือ Antigravity IDE แล้วคลิก **Refresh now**

**ความคมชัดบนแถบเมนูทั้งพื้นหลังสว่างและมืด** — แอปวาดแถบเมนูโดยตรงที่ความละเอียด Retina (2x) บนพื้นหลังสีเทาถ่านเข้ม `#20252B` ทำให้สีของทั้งสามบริการคมชัดเสมอทั้งในโหมดสว่างและโหมดมืดของ macOS

## ถอนการติดตั้ง

```bash
curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.sh | bash
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.ps1 | iex
```

## สัญญาอนุญาต

[MIT](LICENSE) © 2026 Takayuki Miyano · Atlas Associates Inc.
