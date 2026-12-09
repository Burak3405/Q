use super::*;

impl Sim {
    pub fn save_string(&self) -> String {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format!(
            "happy={:.2}\nenergy={:.2}\nstudy={:.2}\nfood={:.2}\nlevel={}\nbowl={:.3}\nstation_x={:.0}\nsaved={}\n",
            self.stats.happy, self.stats.energy, self.stats.study, self.stats.food, self.stats.level, self.bowl, self.station_x, now
        )
    }

    pub fn load_string(&mut self, s: &str) {
        let mut saved = 0u64;
        for line in s.lines() {
            let mut it = line.splitn(2, '=');
            let (k, v) = match (it.next(), it.next()) {
                (Some(k), Some(v)) => (k.trim(), v.trim()),
                _ => continue,
            };
            let f = v.parse::<f32>().ok().filter(|f| f.is_finite());
            match (k, f) {
                ("happy", Some(f)) => self.stats.happy = f.clamp(0.0, 100.0),
                ("energy", Some(f)) => self.stats.energy = f.clamp(0.0, 100.0),
                ("study", Some(f)) => self.stats.study = f.clamp(0.0, 100.0),
                ("food", Some(f)) => self.stats.food = f.clamp(0.0, 100.0),
                ("level", Some(f)) => self.stats.level = (f as u32).max(1),
                ("bowl", Some(f)) => self.bowl = f.clamp(0.0, 1.0),
                ("station_x", Some(f)) => {
                    let (l, r, _) = self.screens.bounds();
                    if f > l && f < r {
                        self.station_x = f;
                    }
                }
                ("saved", _) => saved = v.parse().unwrap_or(0),
                _ => {}
            }
        }
        self.x = self.station_x;
        self.y = self.station_ground();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if saved > 0 && now > saved {
            let mins = (now - saved) as f32 / 60.0;
            if mins > 10.0 {
                self.stats.energy = (self.stats.energy + mins * 3.0).min(100.0);
                self.stats.food = (self.stats.food - mins * 0.1).max(self.stats.food.min(30.0));
                self.stats.happy = (self.stats.happy - mins * 0.02).max(self.stats.happy.min(40.0));
                let h = crate::platform::local_hour();
                let msg = if (5..12).contains(&h) {
                    "Günaydın! Uyandım, hazırım."
                } else if mins > 60.0 * 24.0 {
                    "Neredeydin?! Seni çok özledim!"
                } else {
                    "Hoş geldin! Seni bekliyordum."
                };
                self.say(msg, 4.0);
            } else {
                self.say("Tekrar merhaba!", 2.5);
            }
        } else {
            self.say("Merhaba! Ben Q. Birlikte ders çalışalım mı?", 5.0);
        }
    }
}
