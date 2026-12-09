pub(super) const STUDY_LINES: &[&str] = &[
    "Bu konu zormuş...",
    "Bir sayfa daha!",
    "Not alıyorum...",
    "Hmm, formül neydi?",
    "Integral... integral...",
    "Bunu sınavda sorarlar kesin.",
    "Odaklan Q, odaklan!",
    "Kafam yandı ama devam!",
    "Bu paragrafı üç kere okudum...",
    "Altını çiziyorum, hepsinin.",
    "Bir şey anladım galiba!",
    "Kalemim nerede?",
    "Özet çıkarıyorum...",
    "Bu soruyu çözdüm sanırım!",
    "Hiçbir şey anlamadım galiba.",
    "Çoook sıkıldım.",
    "Patilerim acıdı.",
];
pub(super) const STUDY_TIRED: &[&str] = &["Gözlerim kapanıyor...", "Biraz yoruldum...", "Bir kahve olsa...", "Harfler dans ediyor...", "Bir paragraf daha, sonra mola.", "Gözlerim beni dinlemiyor...", "Yatağım beni özledi mi acaba?"];
pub(super) const AI_START: &[&str] = &["Yapay zekaya sorayım...", "Şunu bir AI'ya danışayım.", "Kısa yoldan çözelim!"];
pub(super) const AI_GOOD: &[&str] = &["Vay, ne hızlı!", "Süper, hemen anlattı!", "Bu sefer doğru söyledi!", "Hmm, mantıklı.", "Benim işimi de alacak..."];
pub(super) const AI_WRONG: &[&str] = &["Bir dakika... bu yanlış!", "Uydurmuş!!", "Bu cevap saçma...", "Olmayan formül yazdı!"];
pub(super) const AI_END: &[&str] = &["En iyisi kendim çalışayım.", "Bir daha mı? Asla.", "Kitap > yapay zeka."];
pub(super) const SCROLL_START: &[&str] = &["Biraz telefona bakayım...", "Sadece 5 dakika...", "Bir mola hakkım var."];
pub(super) const SCROLL_MID: &[&str] = &["Bir video daha...", "Hahaha", "Bu kediyi görmen lazım!", "Son video, söz..."];
pub(super) const SCROLL_END: &[&str] = &["Ne?! Saat kaç olmuş?!", "Zaman nereye gitti?!", "Bu kadar mı kaydırdım?!"];
pub(super) const GAME_MID: &[&str] = &["Hadi hadi hadi!", "Kazanıyoruz!", "Bir el daha!", "Bu boss çok zor!", "Az kalsın!", "Bu sefer kazanırız!"];
pub(super) const SULK_LINES: &[&str] = &["Canım hiçbir şey istemiyor...", "Kimse beni sevmiyor...", "Bırakın beni...", "Kimse oynamıyor benimle...", "Tek başıma otururum ben.", "Kesin başka birisi var.", "Ben kendime yeterim."];
pub(super) const IDLE_LINES: &[&str] = &["Miyav.", "Ne yapıyorsun?", "Sıkıldım biraz.", "Prrr...", "Bugün güzel bir gün.", "Patilerimi yalayayım.", "Pencereden kuş geçti mi?", "Kuyruğum nerede kalmış?", "Seni izliyorum...", "Beni hiç merak etmiyor musun?", "Biraz sıkıldım.", "Köpek miydi o?", "Yoksa başka birisi mi var?"];
pub(super) const PET_LINES: &[&str] = &["Prrr...", "Mrr~", "Biraz daha!", "Seviyorum bunu."];
pub(super) const LAND_LINES: &[&str] = &["Dört ayak üstüne!", "Kediler hep ayakta kalır.", "Hop!", "10 puan!"];
pub(super) const HELD_LINES: &[&str] = &["Bırak beni!", "Heey!", "Ayaklarım yere değmiyor!", "Ensemden tutma!"];
pub(super) const LAMP_OFF: &[&str] = &["Hey, karanlıkta okuyamam!", "Kim söndürdü ışığı?!", "Ama göremiyorum ki!"];
pub(super) const LAMP_AGAIN: &[&str] = &["Yine mi?! Az önce açtım!", "Bilerek yapıyorsun, değil mi?", "Işıkla oynamak yok!", "Ben açtıkça sen kapatıyorsun!", "Hey, burası karanlık!", "Lambamı bırakır mısın?"];
pub(super) const LAMP_ASK: &[&str] = &["Lambayı açar mısın? Hiçbir şey göremiyorum.", "Hava karardı... lambayı yakar mısın?", "Biraz ışık lütfen?", "Karanlıkta harfleri seçemiyorum...", "Karanlık oldu, korkuyorum...", "Bu lamba süs mü?"];
pub(super) const LAMP_THANKS: &[&str] = &["Oh, teşekkürler! Işık geldi.", "Şimdi oldu, görebiliyorum!", "Ah, aydınlık! Teşekkürler.", "Işık geldi, devam!", "Tekrar görebiliyorum, sağ ol!"];
pub(super) const DESK_MOVE: &[&str] = &["Deprem mi?!", "Yeni evim mi olacak?", "Nereye gidiyoruz?", "Yavaş! Kitaplarım düşecek!"];
pub(super) const DESK_CHASE: &[&str] = &["Hey! Masam kaçıyor!", "Masamı nereye götürüyorsun?!", "Bekle beni, masa!", "Masamı geri ver!", "Masa, beni bırakmaaa!", "Masasız ne yaparım ben?"];
pub(super) const DESK_LAND: &[&str] = &["Burası da fena değil.", "Hmm, manzara güzelmiş.", "Başım döndü biraz..."];
pub(super) const BEG_LINES: &[&str] = &["Mama?", "Kabım boş...", "Miyav... (kaba bakar)", "Acıktım... mama verir misin?"];
pub(super) const TAIL_START: &[&str] = &["Bu kuyruk da kimin?!", "Peşimde biri var...", "Dur orada, kuyruk!"];
pub(super) const TAIL_CAUGHT: &[&str] = &["Yakaladım!!", "Hah! Kaçamazsın!", "Benimsin, kuyruk!"];
pub(super) const TAIL_DIZZY: &[&str] = &["Başım döndü... ama kazandım!", "Dünya dönüyor mu, ben mi?", "Dünya dönüyor... ama değdi.", "Kuyruk 0 – Q 1!", "Ne kadar da... çevikim.", "Yakaladım, yaşasın!"];
pub(super) const HUNT_SEE: &[&str] = &["Şşş... bir fare!", "O da ne? Minik bir fare!", "Kıpırdama... bir fare var!", "Avcı modu: açık."];
pub(super) const HUNT_SHOW: &[&str] = &["Bak ne yakaladım!", "Sana hediye getirdim!", "Avcı Q iş başında!"];
pub(super) const HUNT_FREE: &[&str] = &["Güle güle minik dostum!", "Sadece oyundu, koş bakalım!", "Bir dahaki sefere!"];
pub(super) const CANNON_START: &[&str] = &["Bir top mu?! Gülle ben olayım!", "Top atışı! Ben hazırım!", "Uçmaya hazırlanın!"];
pub(super) const CANNON_FLY: &[&str] = &["Wiiiii!", "Uçuyorum!!", "Yuhuuu!"];
pub(super) const CANNON_LAND: &[&str] = &["Bir daha! Bir daha!", "Gördün mü ne kadar uçtum?!", "Başım döndü ama değdi!", "Kedi gülle Q!"];
pub(super) const GREET_BACK: &[&str] = &["Hoş geldin! Seni özledim.", "Geldin mi? Tam seni düşünüyordum.", "Neredeydin? Kitaplar sensiz sıkıcı.", "Yalnız kalmak zormuş."];
pub(super) const FEED_THANKS: &[&str] = &["Mama!! Teşekkürleer!", "Mama sesi! En güzel ses!", "Yaşasın, kabım doldu!", "Aferim insan!"];
pub(super) const EAT_FULL: &[&str] = &["Oh be, doydum!", "Çok lezzetliydi.", "Tıka basa doydum.", "Patilerimi yalayayım biraz."];
pub(super) const EAT_MORE: &[&str] = &["Bitti mi? Biraz daha olsa...", "Kabın dibi göründü...", "Bu kadarcık mı?"];
pub(super) const EAT_GO: &[&str] = &["Gurr gurr gurr... mama!", "Mama kokusu geliyor!", "Bir mola verip atıştırayım."];
pub(super) const HUNGRY_NAG: &[&str] = &["Acıktım... mama ver lütfen!", "Kabım boş... mama verir misin?", "Sağ tık → mama. Lütfeeen!"];
pub(super) const IDLE_HUNGRY: &[&str] = &["Acıktım... Mama verir misin?", "Midem konuşuyor...", "Mama saati geçmedi mi?", "Yemekte ne var?"];
pub(super) const NAP_START: &[&str] = &["Biraz kestireyim...", "Gözlerim kapanıyor...", "Beş dakika uzanayım...", "Yatak beni çağırıyor..."];
pub(super) const WAKE_MORNING: &[&str] = &["Günaydın! İyi uyudum.", "Günaydın! Bugün ne öğreniyoruz?", "Şimdiden sabah olmuş...", "Işıkları kim açtı?"];
pub(super) const WAKE_LINES: &[&str] = &["Mmh... harika bir uykuydu.", "Rüyamda balık gördüm...", "Uyandım! Enerjim tam.", "Rüya görmek acıktırdı."];
pub(super) const WAKE_DESK: &[&str] = &["Masada uyuyakalmışım...", "Boynum tutuldu.", "Kitabın üstünde uyumuşum...", "Uyumadım ki, gözlerimi dinlendiriyordum."];
pub(super) const SLEEP_ORDER: &[&str] = &["İyi geceler...", "Hoş rüyalar bana!", "Tamam, yatağa...", "Erken yatan yol alır.", "Yatayım, sabah erken miyavlayacağım."];
pub(super) const WAKE_ORDER: &[&str] = &["Hı? Uyandım!", "Ne oldu? Yangın mı var?!", "Uyandırdın beni... peki."];
pub(super) const STUDY_ORDER: &[&str] = &["Tamam, kitaplara dönüyorum!", "Peki öğretmenim!", "Kalemimi aldım, başlıyorum."];
pub(super) const LASER_START: &[&str] = &["O kırmızı nokta da ne?!", "Kırmızı nokta! Yakalayacağım!", "Yine o nokta! Bu sefer kaçamaz!", "Ezeli düşmanım! Seni yakalayacağım!"];
pub(super) const LASER_GONE: &[&str] = &["Hey! Nereye gitti?", "Nereye gitti?! Neyse...", "Kayboldu mu?!", "Ben kazandım sayılır.", "İşte böyle kaçarsın!"];
pub(super) const GAME_START: &[&str] = &["{} mı? Ben de oynayacağım!", "{} açıldı! Ben de varım!", "Oyun vakti! {} başlıyor!"];
pub(super) const GAME_END: &[&str] = &["GG! Çok eğlenceliydi.", "Bitti mi? Güzel maçtı.", "GG WP!"];
pub(super) const NIGHT_NAG: &[&str] = &["Saat çok geç oldu... Sen de uyu artık.", "Gece yarısı geçti, yarın yorgun olacaksın.", "Ben esniyorum, sen hâlâ ayaktasın...", "Yarın da bir gün, hadi uyu.", "Gece kuşuyuz yani... peki.", "Bir koyun, iki koyun, üç koyun..."];
pub(super) const POMO_START: &[&str] = &["Birlikte çalışalım! 25 dakika odak.", "Sayaç başladı!"];
pub(super) const POMO_DONE: &[&str] = &["Pomodoro bitti! Mola zamanı!", "25 dakika bitti! Helal olsun bize."];
pub(super) const POMO_STOP: &[&str] = &["Pomodoro iptal. Mola!", "Sayaç durdu. Sonra devam ederiz."];
pub(super) const ZOOM_START: &[&str] = &["Çoook mutluyum!", "Enerjim taştı!!", "Koşmam lazım, hemen şimdi!", "Ayaklarım kendi kendine hareket ediyor.", "Koş koş koş!"];
pub(super) const ZOOM_END: &[&str] = &["Hah... hah... çok koştum.", "Of, nefes nefese kaldım.", "Bu turu ben kazandım!", "Maraton koşmuşum gibi hissediyorum.", "Biraz oturmam lazım."];
pub(super) const FORGIVE: &[&str] = &["Tamam... affettim seni.", "Peki... bir daha olmasın.", "Hmph. Tamam, barıştık.", "Duygularımla oynuyorsun."];
pub(super) const SULK_OVER: &[&str] = &["Neyse... biraz daha iyiyim.", "Geçti galiba...", "Neyse... büyüklük bende kalsın."];
pub(super) const PET_ENOUGH: &[&str] = &["Yeter ama! Tüylerim karıştı.", "Bu kadar sevgi yeter!", "Tüylerim elektriklendi!", "Yeter, bak tırmalarım!"];
pub(super) const HARD_LAND: &[&str] = &["Of... başım döndü.", "Ay... yıldızlar görüyorum.", "Bu sert oldu...", "Sanırım kafamı vurdum."];
pub(super) const AI_CAUGHT: &[&str] = &["Tamam tamam, kendim çalışırım.", "Yakalandım... kitaba dönüyorum.", "Biraz daha kullansaydım..."];
