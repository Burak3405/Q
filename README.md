# Q — masaüstü kedin

Q, ekranının sağ altında kotatsu masasında ders çalışan küçük bir kedi. Yatma zamanı gelince masa bir duman bulutuyla yatağa dönüşür, kalkınca tekrar masa olur.

## Neden Q?
Bilgisayar başında geçirilen uzun saatlere eşlik edecek bir şey olsun istedim. Ama bilgisayarı yavaşlatan, fanı çalıştıran, arka planda yüzlerce MB yiyen bir şey değil. Q bu yüzden var: ekranın köşesinde yaşayan, sen çalışırken o da ders çalışan, varlığını kaynak tüketimiyle değil küçük tepkileriyle hissettiren bir kedi. Hiçbir resim ya da ses dosyası yok, her şey kodla çiziliyor. Sonuç: tek bir ~1 MB `Q.exe`, ~6 MB RAM; uyurken tek çekirdeğin ~%0,7'si, ders çalışırken ~%1,6'sı (i5-12600KF'de ölçüldü).

![Q masasında, yatağında ve mama kabının başında](docs/q.png)

## İndirme
[Son sürümün `Q.exe` dosyasını indir](https://github.com/Burak3405/Q/releases/latest/download/Q.exe), çift tıkla, o kadar. Kurulum gerekmez. Yeni sürüme geçmek için yeni exe'yi eskisinin yerine koyman yeterli; Q kendi kendine güncellenmez.

Exe imzasız olduğu için Windows ilk açılışta "Windows bilgisayarınızı korudu" uyarısı gösterebilir: **Ek bilgi → Yine de çalıştır** de. Q internete bağlanmaz; sadece müzik ve oyun algılamak için çalışan programlara bakar ve ayarlarını `%APPDATA%\Q\q.ini` dosyasına yazar.

Sağ tık menüsünden **Windows açılınca başlat** seçeneğini açabilirsin.

## Kaynaktan derleme
```
cargo build --release
target\release\Q.exe
```

## Etkileşim
| Ne yaparsan | Q ne yapar |
|---|---|
| Üstüne tıkla / fareyle kafasını okşa | Mırlar, kalpler çıkar, mutluluk artar |
| Tutup sürükle | Ensesinden asılır, fareyi sağa sola götürdükçe sarkaç gibi sallanır; bırakınca havada dönüp **4 ayağının üstüne düşer** (yüksekten atarsan başı döner) |
| Fırlat | Ekran kenarlarından seker |
| Fareyi üstünde beklet | Stat paneli açılır |
| Masayı (boş yerinden) sürükle | Köşesini taşırsın; Q masadaysa "Deprem mi?!" diye şaşırır |
| Lambaya tıkla | Lamba açılır/kapanır (akşam kendiliğinden yanar). Ders çalışırken söndürürsen söylenir; hava kararınca lambayı açmanı ister, açmazsan kendisi açar |
| Mama kabına tıkla | Mama koyarsın; kap boşsa Q başında bekler |
| Sağ tık → **Top atışı** | Q bir topun içine atlar. Namlu fareni takip eder: basılı tutup gücü doldur, bırakınca Q uçar. Sağ tık ya da Esc ile vazgeçersin |
| Sağ tık | Menü: sev, mama ver, ders çalış, Pomodoro, lazerle oyna, top atışı, uyu, renk/boyut, gizle |

## Statlar
- **Mutluluk** — ders çalışınca azalır; sevilince, oyun oynayınca, reels izleyince artar
- **Enerji** — çalışınca/oynayınca azalır; uyuyunca dolar (gece daha çabuk yorulur)
- **Ders** — çalışınca artar. Yapay zekaya sorunca önce hızlı artar, sonra AI saçmalar ve **düşer**
- **Tokluk** — zamanla azalır

## Özel olaylar
- **Ders %100** → Sınav! Terler, A+ alır, mezuniyet şapkası takar, konfeti; sınıf atlar ve masasındaki kitap yığını büyür
- **Mutluluk %100** → Üç oyundan biri: ekranın altında deli gibi koşar (zoomies), başı dönene kadar **kuyruğunu kovalar** ya da bir **fare avlar** (pusuya yatar, yakalar, sana gösterir, sonra salar)
- **Mutluluk %0** → Yatağına küser, başının üstünde yağmur bulutu; sevilince barışır
- **Enerji %0** → Nerede olursa uyuyakalır (masada kafası kitapta)
- **Doomscroll** → Yatakta telefon kaydırırken zamanın nasıl geçtiğini anlamaz (başının üstünde hızlı dönen saat). Üstüne tıklarsan kendine gelir
- **Aç kalırsa** mama ister; çok uzun aç kalırsa çekmecedeki gizli atıştırmalığını bulur

![Q kuyruğunu kovalarken, fare avlarken, toptan uçarken, gerinirken ve yatağını yoğururken](docs/oyunlar.png)

## Günlük hâlleri
- Uyumadan önce yatağını patileriyle **yoğurur**
- Uyanınca **gerinir**; masada uyuyakaldıysa kollarını yukarı uzatır
- 260'tan fazla cümlesi var; aynı cümleyi art arda söylemez

## Bilgisayarındakilere tepkileri
- **Müzik** (Spotify, tarayıcı, Windows medya kontrolünü kullanan her şey): pembe kulaklık takar, şarkı adını söyler, sesin ritmine göre kafa sallar
- **Oyun** (Steam / Epic kütüphanesinden çalışan oyun): "X mı? Ben de oynayacağım!" deyip oyun konsolunu çıkarır
- **Tam ekran** uygulama/oyun açıkken gizlenir (menüden kapatılabilir)
- Uzun süre bilgisayardan uzak kalıp dönünce "Hoş geldin!" der; gece geç saatte uyumanı söyler

Kayıt dosyası: `%APPDATA%\Q\q.ini` (Q kapalıyken geçen süreyi hesaba katar).

## Kod
- `src/sim.rs` — beyin: statlar, aktiviteler, olaylar
  - `src/sim/appearance.rs` — Q'nun o anki görünüşü (poz, yüz ifadesi)
  - `src/sim/games.rs` — oyunlar: koşuşturma, kuyruk kovalama, fare avı, top atışı
  - `src/sim/physics.rs` — tutma, fırlatma, uçuş
  - `src/sim/lines.rs` — Q'nun cümleleri
  - `src/sim/save.rs` — `q.ini` kaydı
  - `src/sim/tests.rs` — testler (`cargo test`)
- `src/draw.rs` — Q'nun ve masanın vektör çizimi (tiny-skia)
- `src/look.rs` — poz/ifade tanımları ve renk paletleri
- `src/text.rs` — yazı çizimi (fontlar çalışırken C:\Windows\Fonts'tan yüklenir)
- `src/platform.rs` — Win32: katmanlı pencereler, tepsi ikonu, menü, ses seviyesi
- `src/sense.rs` — arka plan: medya ve oyun algılama
- `src/olc.rs` — ölçüm modu: `Q.exe --olc` ile işlemci ve bellek kullanımını `%APPDATA%\Q\olc.log`'a yazar
- `src/voice.rs` — Q'nun sesi: gerçek kedi kayıtlarının ölçümlerinden sentezlenen miyavlar, mırlama, tıslama (şimdilik uygulamada kullanılmıyor)
- `tools/qana/` — ses analiz aracı (sentez şablonlarını kayıtlardan çıkarır)

Önizleme: `cargo build --release --features preview`, sonra `preview\` klasöründen `..\target\release\Q.exe --preview` çalıştır. Tüm pozları PNG olarak çizer.
