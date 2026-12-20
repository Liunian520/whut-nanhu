use super::*;
const NAMES: [&str; 6] = [
    "操场约跑",
    "植物图鉴",
    "食堂寻味",
    "动物相册",
    "校园帮送",
    "东门探店",
];
const TITLES: [&str; 6] = [
    "南湖跑者",
    "植物观察员",
    "南湖食客",
    "校园摄影师",
    "校园帮手",
    "东门探店达人",
];
const HINTS: [[&str; 2]; 6] = [
    [
        "按 G 起跑，沿红色跑道依次通过标线。",
        "按住 Shift 加速，离开跑道会中断计时。",
    ],
    [
        "进图书馆借图鉴，去梅岭和东楼前按 G 观察。",
        "两处都记录后，回借阅台按 G 归还图鉴。",
    ],
    [
        "找齐四家食堂的招牌菜，在指定窗口按 G。",
        "热干面、油饼包烧麦、手工水饺、米酒汤圆。",
    ],
    [
        "K 切换观赏点，镜头对焦后按 G 拍摄。",
        "左右键翻看本轮照片，重拍会替换旧照片。",
    ],
    [
        "在驿站柜台按 G 取件，跟随青色箭头出发。",
        "找到宿舍楼门前挥手的同学，按 G 交件。",
    ],
    [
        "进店到柜台按 G，南北两侧各有十二家。",
        "印章按从西到东排列，一家店只能盖一次。",
    ],
];
const COLORS: [u32; 6] = [0xfbc36a, 0x87deb0, 0xff9c75, 0x93c9fa, 0x65dfcf, 0xf3accc];
struct Paper {
    x: f32,
    y: f32,
    s: f32,
}
impl Paper {
    fn new() -> Self {
        let (w, h) = (screen_width(), screen_height());
        let s = ((w - 28.) / 846.).min((h - 26.) / 534.).clamp(0.1, 1.28);
        Self {
            x: w * 0.5 - 423. * s,
            y: h * 0.5 - 267. * s,
            s,
        }
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, n: u32) {
        panel(
            self.x + x * self.s,
            self.y + y * self.s,
            w * self.s,
            h * self.s,
            c(n),
        );
    }
    fn label(&self, f: &Font, text: &str, x: f32, y: f32, size: f32, n: u32) {
        label(
            f,
            text,
            self.x + x * self.s,
            self.y + y * self.s,
            (size * self.s).round().max(1.) as u16,
            c(n),
            false,
        );
    }
    fn dot(&self, x: f32, y: f32, r: f32, n: u32) {
        draw_circle(self.x + x * self.s, self.y + y * self.s, r * self.s, c(n));
    }
    fn line(&self, a: (f32, f32), b: (f32, f32), t: f32, n: u32) {
        draw_line(
            self.x + a.0 * self.s,
            self.y + a.1 * self.s,
            self.x + b.0 * self.s,
            self.y + b.1 * self.s,
            t * self.s,
            c(n),
        );
    }
    fn cursor(&self) -> Vec2 {
        (Vec2::from(mouse_position()) - pt(self.x, self.y)) / self.s
    }
    fn row(&self) -> Option<usize> {
        let p = self.cursor();
        (0..6).find(|&i| Rect::new(22., 92. + i as f32 * 62., 292., 56.).contains(p))
    }
    fn button(&self) -> bool {
        Rect::new(358., 406., 456., 48.).contains(self.cursor())
    }
    fn print(&self, t: Topic, n: u32) {
        let dark = 0x1c3647;
        self.rect(358., 91., 456., 172., dark);
        // Campus skyline, treetops and a subject drawn on top of the print.
        self.dot(749., 133., 24., n);
        for i in 0..14 {
            let x = 358. + i as f32 * 32.;
            let h = 22. + (i * 31 % 42) as f32;
            self.rect(x, 240. - h, 28., h, 0x305064);
            for k in 0..3 {
                self.rect(x + 4., 245. - h + 5. * k as f32, 20., 2., 0x527385);
            }
            self.dot(x + 17., 228., 13., 0x267064);
        }
        self.rect(358., 237., 456., 26., 0x2a655e);
        self.dot(585., 177., 77., 0x122a3b);
        let cream = 0xfff2cd;
        let ink = 0x152c3d;
        match t {
            Run => {
                for (i, r) in [37., 32., 26., 20.].into_iter().enumerate() {
                    let color = if i == 3 { 0x358077 } else { 0xc96748 };
                    for x in [556., 614.] {
                        self.dot(x, 177., r, color);
                        self.dot(x, 177., r - 1.4, cream);
                        self.dot(x, 177., r - 2.7, color);
                    }
                    self.rect(556., 177. - r, 58., r * 2., color);
                    self.rect(556., 178. - r, 58., 1.4, cream);
                    self.rect(556., 175. + r, 58., 1.4, cream);
                }
                self.rect(579., 197., 3., 17., cream);
                self.dot(619., 148., 6., n);
            }
            Plants => {
                for k in [-1., 1.] {
                    let x = if k < 0. { 527. } else { 585. };
                    self.rect(x, 152., 58., 63., n);
                    self.rect(x + 4., 147., 50., 63., cream);
                    for j in 0..4 {
                        self.rect(x + 10., 161. + j as f32 * 10., 36., 2., 0x9eac94);
                    }
                }
                self.line((586., 210.), (605., 128.), 4., 0x328366);
                for (x, y) in [(588., 156.), (616., 137.), (612., 165.)] {
                    self.dot(x, y, 13., 0x48a883);
                    self.line((x, y), (596., 171.), 3., 0x328366);
                }
            }
            Taste => {
                self.dot(585., 171., 49., n);
                self.rect(534., 120., 103., 50., 0x122a3b);
                self.rect(530., 166., 110., 8., cream);
                self.rect(561., 215., 48., 5., cream);
                for i in 0..3 {
                    let x = 558. + i as f32 * 14.;
                    self.line((x, 158.), (x + 6., 141.), 3., cream);
                }
                for x in [591., 603.] {
                    self.line((x, 166.), (x + 34., 121.), 5., 0xc88452);
                }
            }
            Photos => {
                self.rect(530., 147., 110., 69., n);
                self.rect(564., 136., 41., 18., cream);
                self.rect(530., 166., 110., 32., 0x355875);
                for (r, col) in [(30., cream), (25., ink), (18., 0x406587)] {
                    self.dot(585., 181., r, col);
                }
                self.dot(577., 173., 5., WHITE_SMOKE);
                self.dot(628., 157., 4., cream);
            }
            Courier => {
                self.rect(538., 147., 94., 70., 0xd49b61);
                self.rect(534., 138., 102., 20., 0xefbc80);
                self.rect(576., 138., 18., 79., n);
                self.rect(601., 185., 23., 19., cream);
                self.rect(604., 190., 17., 4., ink);
            }
            Shops => {
                self.rect(533., 150., 104., 68., cream);
                self.rect(545., 173., 36., 34., 0x386078);
                self.rect(593., 173., 32., 45., 0x406b75);
                for i in 0..8 {
                    let x = 529. + i as f32 * 14.;
                    let col = if i % 2 == 0 { 0xd16a65 } else { 0xffdeb3 };
                    self.rect(x, 135., 14., 23., col);
                    self.dot(x + 7., 158., 7., col);
                }
            }
        }
    }
}
const WHITE_SMOKE: u32 = 0xf0f6f6;
impl Game {
    pub fn journal_input(&mut self, click: bool) -> bool {
        use KeyCode::*;
        let p = Paper::new();
        let j = &mut self.journal;
        for (i, k) in [Key1, Key2, Key3, Key4, Key5, Key6].into_iter().enumerate() {
            if is_key_pressed(k) || click && p.row() == Some(i) {
                j.selected = TOPICS[i];
            }
        }
        if is_key_pressed(Down) || is_key_pressed(S) {
            j.selected = TOPICS[(j.selected as usize + 1) % 6];
        }
        if is_key_pressed(Up) || is_key_pressed(W) {
            j.selected = TOPICS[(j.selected as usize + 5) % 6];
        }
        if j.selected == Photos {
            if is_key_pressed(Left) {
                j.page = (j.page + 2) % 3;
            }
            if is_key_pressed(Right)
                || click && Rect::new(358., 91., 456., 172.).contains(p.cursor())
            {
                j.page = (j.page + 1) % 3;
            }
        }
        if is_key_pressed(Enter) || click && p.button() {
            let topic = j.selected;
            self.begin_activity(topic);
            return true;
        }
        if is_key_pressed(Backspace) {
            self.clear_activity();
            self.deliveries.tracking = None;
            self.wildlife.watching = false;
            self.say("已结束引导，收集进度保留".into());
            return true;
        }
        false
    }
    pub fn journal_panel(&self, f: &Font) {
        let p = Paper::new();
        let j = &self.journal;
        let t = j.selected;
        let idx = t as usize;
        let tint = COLORS[idx];
        let sub = 0xa2b9cb;
        let muted = 0x30495d;
        let ink = 0x102130;
        let white = WHITE_SMOKE;
        let text = |v: &str, x, y, size, n| p.label(f, v, x, y, size, n);
        panel(
            0.,
            0.,
            screen_width(),
            screen_height(),
            Color::new(0.008, 0.026, 0.044, 0.68),
        );
        p.rect(0., 0., 846., 534., ink);
        p.rect(0., 0., 846., 4., tint);
        p.rect(332., 76., 1., 396., muted);
        text("南湖校园手册", 30., 48., 26., white);
        text("自由漫游", 219., 47., 15., sub);
        text(
            &format!("收藏徽章    {} / 6", j.records.badges.count_ones()),
            610.,
            45.,
            16.,
            tint,
        );
        text("F2  返回", 752., 45., 15., white);
        p.rect(24., 67., 798., 1., muted);
        let row = p.row();
        for (i, task) in TOPICS.iter().copied().enumerate() {
            let y = 92. + i as f32 * 62.;
            let (n, total) = self.progress(task);
            let sel = task == t;
            let color = COLORS[i];
            p.rect(
                22.,
                y,
                292.,
                56.,
                if sel {
                    0x254356
                } else if row == Some(i) {
                    0x20384b
                } else {
                    0x172b3d
                },
            );
            if sel {
                p.rect(22., y, 4., 56., color);
            }
            p.dot(
                51.,
                y + 27.,
                14.,
                if j.records.badges & (1 << i) != 0 {
                    color
                } else {
                    muted
                },
            );
            text(
                &(i + 1).to_string(),
                46.,
                y + 33.,
                16.,
                if j.records.badges & (1 << i) != 0 {
                    ink
                } else {
                    white
                },
            );
            text(NAMES[i], 78., y + 27., 18., if sel { color } else { white });
            text(&format!("{n} / {total}"), 243., y + 27., 14., sub);
            p.rect(78., y + 38., 211., 3., muted);
            p.rect(78., y + 38., 211. * n as f32 / total as f32, 3., color);
        }
        let photo = j.photos[j.page].as_ref().filter(|_| t == Photos);
        if let Some(tex) = photo {
            p.rect(358., 91., 456., 172., 0x0a1925);
            draw_texture_ex(
                tex,
                p.x + 433. * p.s,
                p.y + 91. * p.s,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(pt(306., 172.) * p.s),
                    ..Default::default()
                },
            );
        } else {
            p.print(t, tint);
        }
        let caption = if t == Photos {
            format!(
                "{} / 3   {}",
                j.page + 1,
                ["猫", "绿头鸭", "树麻雀"][j.page]
            )
        } else if let Some(best) = j.records.lap.filter(|_| t == Run) {
            format!("最佳 {}", trial_clock(best))
        } else {
            TITLES[idx].into()
        };
        let cw = if t == Run { 167. } else { 133. };
        p.rect(358., 91., cw, 32., 0x11212e);
        text(&caption, 370., 113., 14., tint);
        let goal = if t == Photos && self.progress(Photos).0 != 3 {
            format!("下一处   /   {}", self.objective(t))
        } else {
            self.objective(t)
        };
        text(&goal, 358., 303., 22., white);
        for (k, line) in HINTS[idx].iter().enumerate() {
            text(line, 358., 338. + k as f32 * 27., 16., sub);
        }
        p.rect(358., 406., 456., 48., if p.button() { white } else { tint });
        let (n, total) = self.progress(t);
        let action = match t {
            Run if self.running() => "重新前往起跑线",
            Run => "前往起跑线",
            Photos => "打开取景器",
            Courier if self.next_delivery().is_some_and(|i| self.carrying(i)) => "继续送件导航",
            _ if n == total => "本轮已完成，返回漫游",
            _ => "前往下一站",
        };
        text(action, 375., 437., 18., ink);
        text("回车", 751., 436., 16., ink);
        p.rect(24., 476., 798., 1., muted);
        text("数字 1 - 6 选择    ·    退格 结束引导", 30., 511., 14., sub);
        text(
            "徽章和最佳成绩保留    ·    照片仅限本轮",
            501.,
            511.,
            14.,
            sub,
        );
    }
}
