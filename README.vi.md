🇬🇧 [English](README.md) · 🇯🇵 [日本語](README.ja.md) · 🇪🇸 [Español](README.es.md) · 🇸🇦 [العربية](README.ar.md) · 🇫🇷 [Français](README.fr.md) · 🇩🇪 [Deutsch](README.de.md) · 🇨🇳 [简体中文](README.zh.md) · 🇰🇷 [한국어](README.ko.md) · 🇧🇷 [Português](README.pt.md) · 🇳🇱 [Nederlands](README.nl.md) · 🇮🇹 [Italiano](README.it.md) · 🇻🇳 Tiếng Việt · 🇮🇩 [Bahasa Indonesia](README.id.md) · 🇹🇭 [ไทย](README.th.md)

# 🎚️ AI Usage Barometer

**Theo dõi Claude, Codex và Gemini trong nháy mắt theo thời gian thực trên 3 vị trí của Mac: thanh menu, biểu tượng Dock và thanh nổi.**

| Dịch vụ AI | Màu sắc | Nguồn hỗ trợ |
|:---|:---|:---|
| **Claude** | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | Claude Code (API sử dụng OAuth & Keychain) |
| **Codex** | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | Codex CLI & web token (`5h` & `1w`) |
| **Gemini** | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` | Google Antigravity Desktop & IDE (`5h` & `1w`) |

<img src="assets/hero.svg" alt="AI Usage Barometer trên thanh menu, biểu tượng Dock và thanh nổi" width="725">

## ⚡ Cài đặt — dán một dòng này vào Terminal

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

Đó là ứng dụng. Không cần Homebrew, không cần Xcode. macOS 13 trở lên. Lần chạy đầu tiên nó sẽ hỏi bạn muốn đặt nó ở đâu — thanh menu, biểu tượng Dock hay thanh nổi — và bạn đổi ý lúc nào cũng được từ menu của nó.

Windows (PowerShell — Windows 10/11, `.exe` gốc duy nhất, khay hệ thống / thanh tác vụ / thanh nổi):

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install.ps1 | iex
```

## Chỉ một mục trên thanh menu

Claude, Codex và Gemini dùng chung một mục, ngăn bởi một vạch mảnh. Thanh theo kiểu pin: **phần đầy là dung lượng còn lại**, phần chấm là đã dùng. Phần trăm cũng là lượng còn lại.

```text
5h ███░·  1w ██░░·  │  5h ████·  1w ███░·  │  5h ████·  1w ███░·
└──── Claude ────┘     └───── Codex ─────┘     └──── Gemini ────┘
```

Thanh menu được vẽ trực tiếp ở độ phân giải Retina (2x) nên mỗi dịch vụ giữ được màu riêng trong cùng một mục.

Cả ba bảng màu đều có độ bão hòa và tương phản cao: Claude dùng cam, Codex dùng
lục lam và Gemini dùng xanh ngọc lục bảo. Khi còn 11–30%, màu cảnh báo pha cam hoặc xanh rêu; khi còn 10% trở xuống, màu nguy
cấp pha đỏ tươi hoặc hồng ngọc. Codex giữ thành phần xanh lam mạnh trong cả hai màu pha:

| Mức | Đã dùng | Claude | Codex | Gemini |
|---|---:|---|---|---|
| bình thường | 0–69% đã dùng | ![#C66D28](assets/colors/claude-healthy.svg) `#C66D28` | ![#1A8BA6](assets/colors/codex-healthy.svg) `#1A8BA6` | ![#158F6A](assets/colors/gemini-healthy.svg) `#158F6A` |
| cảnh báo | 70–89% đã dùng | ![#B65A1E](assets/colors/claude-warning.svg) `#B65A1E` | ![#52768A](assets/colors/codex-warning.svg) `#52768A` | ![#5E7B3A](assets/colors/gemini-warning.svg) `#5E7B3A` |
| nguy cấp | 90–100% đã dùng | ![#C52E22](assets/colors/claude-critical.svg) `#C52E22` | ![#783F78](assets/colors/codex-critical.svg) `#783F78` | ![#8C3B5A](assets/colors/gemini-critical.svg) `#8C3B5A` |

## Cài đặt

Nhấp vào thanh và chọn **⚙ Display settings**. Bảng cài đặt vẫn mở để bạn thay đổi nhiều tùy chọn liên tiếp mà không phải mở lại sau mỗi lần nhấp. Nhấn **Save** áp dụng thay đổi tức thì (0ms) và **Refresh now** bỏ qua bộ nhớ đệm cục bộ (`--force`) để lấy hạn ngạch trực tiếp ngay lập tức.

Giao diện ứng dụng chỉ hiển thị bằng tiếng Anh. Tài liệu GitHub này vẫn được cung cấp bằng 14 ngôn ngữ.

| Tùy chọn | Tác dụng |
|---|---|
| **Claude** (`ON` / `OFF`) | Hiện hoặc ẩn hoàn toàn Claude (áp dụng cho cả `5h` và `1w`) |
| **Claude `5h`** + **`%`** | Hiện hoặc ẩn khung 5 giờ và phần trăm |
| **Claude `1w`** + **`%`** | Hiện hoặc ẩn khung 1 tuần (7d) và phần trăm |
| **Codex** (`ON` / `OFF`) | Hiện hoặc ẩn hoàn toàn Codex (áp dụng cho cả `5h` và `1w`) |
| **Codex `5h`** + **`%`** | Hiện hoặc ẩn khung 5 giờ (Codex 5h) và phần trăm |
| **Codex `1w`** + **`%`** | Hiện hoặc ẩn khung 1 tuần (Codex 7d) và phần trăm |
| **Gemini** (`ON` / `OFF`) | Hiện hoặc ẩn hoàn toàn Gemini (áp dụng cho cả `5h` và `1w`) |
| **Gemini `5h`** + **`%`** | Hiện hoặc ẩn khung 5 giờ (`5h`) và phần trăm |
| **Gemini `1w`** + **`%`** | Hiện hoặc ẩn khung 1 tuần (`1w` / 7d) và phần trăm |
| **Vị trí** (`Menu bar` / `Dock icon` / `Floating bar`) | Chọn bất kỳ sự kết hợp nào trong ba vị trí hiển thị |
| **Khoảng thời gian làm mới** (`1m` / `3m` / `5m`) | 1 phút, 3 phút hoặc 5 phút |

Khi ẩn mọi đồng hồ, mục trung tính `AI …` vẫn còn để mở cài đặt. Màu chỉ do các thanh đang hiển thị quyết định. Cài đặt nằm ở `~/.cache/claude-codex-bar/` và được giữ qua các bản cập nhật.

Khi tắt Claude, Codex hoặc Gemini, việc cập nhật dữ liệu của dịch vụ đó sẽ dừng lại. Các cài đặt `5h`, `1w` và phần trăm vẫn hiển thị mờ và bị khóa; các giá trị trước đó sẽ được khôi phục khi bật lại dịch vụ.

Nếu bỏ chọn cả khung `5h` và `1w` của một dịch vụ, dịch vụ cùng các lỗi của nó sẽ bị ẩn hoàn toàn và nguồn dữ liệu sẽ không được truy vấn.

Ứng dụng tự động kiểm tra GitHub Releases mỗi 15 phút và tự động cập nhật trong nền (Universal Binary cho cả Apple Silicon và Intel Mac) khi có bản phát hành mới.

## Ứng dụng — chọn nơi nó ở

Thanh menu không phải lúc nào cũng dùng được. Trên một số máy Mac, mục trạng
thái bị đặt ra ngoài màn hình và không bao giờ được vẽ, còn cạnh phần khuyết
thì có khi chẳng còn chỗ. Ứng dụng đặt đúng những thanh đo ấy vào nơi bạn chọn.

| Nơi đặt | Nội dung |
|---|---|
| **Thanh menu** | Mục trạng thái của chính ứng dụng, hiển thị một dòng |
| **Biểu tượng Dock** | Chính biểu tượng Dock trở thành thanh đo. Không tốn chỗ màn hình |
| **Thanh nổi** | Một thanh nhỏ luôn nằm trên cùng. Kéo tới đâu tuỳ bạn |

Cả ba độc lập với nhau — bật tổ hợp nào cũng được. Nhấp chuột phải vào thanh,
vào biểu tượng Dock hoặc vào mục trên thanh menu để mở cài đặt: bật tắt từng
dịch vụ, phần trăm, nơi hiển thị, và **Details…** để mở bảng có thời gian hồi.

Tắt bớt một thanh đo là trả lại chỗ: mục sẽ co vừa đúng phần còn lại, và thanh menu được hưởng phần dôi ra.

Mũi tên màu cam nghĩa là có bản cập nhật đang chờ. **Update to vX.Y.Z** ngay trong menu đó sẽ cài tại chỗ.

Một dòng là xong, không cần Xcode. macOS 13 trở lên.

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/install-app.sh)"
```

Ứng dụng đã được Apple ký và công chứng, nên tải về là mở được ngay — không cảnh báo, không cần nhấp chuột phải.

Hoặc chạy từ mã nguồn, cách này thì cần Xcode:

```bash
git clone https://github.com/taka-avantgarde/ai-usage-barometer.git
cd ai-usage-barometer/app && swift run
```

## Nguồn dữ liệu

**Claude** được đọc từ endpoint OAuth `api.anthropic.com/api/oauth/usage`, dùng token mà Claude Code đã lưu trong Keychain của macOS (`Claude Code-credentials`, hoặc `~/.claude/.credentials.json`). Không ghi vào hai nơi đó, và token chỉ rời máy trong yêu cầu gửi tới Anthropic. Lần đầu chạy hãy chọn **Luôn cho phép**.

Kết quả được lưu đệm trong khoảng làm mới, nên mỗi khoảng chỉ gọi endpoint tối đa một lần. Nếu thất bại, giá trị hợp lệ gần nhất vẫn hiển thị.

**Codex** được đọc từ trình hỗ trợ cục bộ `codex-usage.sh` trong `.ai-usage-barometer/`. Nó theo dõi cả hai khung `5h` và `1w` (`7d`) theo thứ tự `5h → 1w` (ngay cả khi khung 5 giờ chưa được sử dụng).

**Gemini** được đọc từ trình hỗ trợ cục bộ `gemini-usage.sh` đi kèm với ứng dụng. Nó hỗ trợ cả Antigravity Desktop App 2.x (`~/.gemini/antigravity/daemon/*.json`) và Antigravity IDE (bao gồm Gemini 4 và Gemini 3.8), đọc an toàn cả hai khung `5h` và `1w` theo thứ tự `5h → 1w` cục bộ qua Connect RPC (`RetrieveUserQuotaSummary` / `GetUserStatus`), SQLite (`state.vscdb`) và dự phòng bộ nhớ đệm nguyên tử mà không cần gọi API bên ngoài hay ghi thông tin đăng nhập.

## Khắc phục sự cố

**Hiện cảnh báo Claude.** Mở menu thả xuống để xem lý do. *Sign in to Claude Code again* nghĩa là token OAuth đã hết hạn — hãy đăng nhập lại qua Claude Code CLI hoặc tiện ích IDE. **Đây không phải ứng dụng Claude trên desktop**: đăng nhập vào Claude.app không làm mới token này. *Rate limited* sẽ tự hết; ứng dụng sẽ chờ 15 phút và hiển thị thời gian còn lại.

**Hiện cảnh báo Codex.** Thiếu trợ lý hoặc Codex chưa tạo dữ liệu. Chạy lại trình cài đặt rồi dùng Codex CLI một lần.

**Gemini hiển thị cảnh báo.** Antigravity chưa được khởi chạy hoặc trình trợ giúp cục bộ đang chờ dữ liệu. Hãy mở Antigravity Desktop hoặc Antigravity IDE rồi nhấp **Refresh now**.

**Độ rõ nét của thanh menu trên hình nền sáng hoặc tối.** Ứng dụng vẽ trực tiếp bề mặt thanh menu ở độ phân giải Retina (2x) trên nền than tối `#20252B`, giữ cho cả ba bảng màu luôn sắc nét trong cả chế độ sáng và tối của macOS.

## Gỡ cài đặt

```bash
curl -fsSL https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.sh | bash
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/taka-avantgarde/ai-usage-barometer/main/uninstall.ps1 | iex
```

## Giấy phép

[MIT](LICENSE) © 2026 Takayuki Miyano · Atlas Associates Inc.
