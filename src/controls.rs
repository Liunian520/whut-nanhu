use super::*;
#[cfg(target_os = "windows")]
#[link(name = "user32")]
unsafe extern "system" {
    fn GetActiveWindow() -> isize;
    fn GetForegroundWindow() -> isize;
    fn GetCursorPos(p: *mut [i32; 2]) -> i32;
    fn GetClientRect(hwnd: isize, rect: *mut [i32; 4]) -> i32;
    fn ClientToScreen(hwnd: isize, p: *mut [i32; 2]) -> i32;
    fn SetCursorPos(x: i32, y: i32) -> i32;
}
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn nanhu_status() -> i32;
    fn nanhu_dx() -> f32;
    fn nanhu_dy() -> f32;
    fn nanhu_mode(mode: i32);
    fn nanhu_event(active: i32);
}
fn focused() -> bool {
    #[cfg(target_os = "windows")]
    // Both handles must refer to this thread's active game window.
    unsafe {
        let active = GetActiveWindow();
        active != 0 && active == GetForegroundWindow()
    }
    #[cfg(target_arch = "wasm32")]
    unsafe {
        nanhu_status() >= 0
    }
    #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
    {
        true
    }
}
// Some Windows devices send absolute WM_INPUT positions. Read a pair of
// local cursor samples instead, re-anchoring only when we run out of space.
#[derive(Default)]
struct Look {
    #[cfg(target_os = "windows")]
    previous: Option<Vec2>,
    smooth: Vec2,
}
impl Look {
    #[cfg(target_os = "windows")]
    fn sample(&mut self) -> Vec2 {
        let mut p = [0; 2];
        let mut origin = [0; 2];
        let mut rect = [0; 4];
        // SAFETY: all buffers have the layout of Win32 POINT or RECT, and
        // changes to the pointer are limited to our active, captured client.
        unsafe {
            let hwnd = GetActiveWindow();
            if hwnd == 0
                || hwnd != GetForegroundWindow()
                || GetClientRect(hwnd, &mut rect) == 0
                || ClientToScreen(hwnd, &mut origin) == 0
                || GetCursorPos(&mut p) == 0
                || rect[2] < 80
                || rect[3] < 80
            {
                self.previous = None;
                return Vec2::ZERO;
            }
            let size = pt(rect[2] as f32, rect[3] as f32);
            let at = pt((p[0] - origin[0]) as f32, (p[1] - origin[1]) as f32);
            let delta = at - self.previous.unwrap_or(at);
            self.previous = Some(at);
            if at.min(size - at).min_element() < 16. && hwnd == GetForegroundWindow() {
                let (x, y) = (rect[2] / 2, rect[3] / 2);
                if SetCursorPos(origin[0] + x, origin[1] + y) != 0 {
                    self.previous = Some(pt(x as f32, y as f32));
                }
            }
            delta
        }
    }
    #[cfg(target_arch = "wasm32")]
    fn sample(&mut self) -> Vec2 {
        unsafe { pt(nanhu_dx(), nanhu_dy()) }
    }
    #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
    fn sample(&mut self) -> Vec2 {
        -mouse_delta_position() * pt(screen_width(), screen_height()) * 0.5
    }
    fn filter(&mut self, raw: Vec2, dt: f32) -> Vec2 {
        if !raw.is_finite() || raw.length_squared() > 320. * 320. || dt > 0.15 {
            self.smooth = Vec2::ZERO;
            return Vec2::ZERO;
        }
        let step = dt.clamp(0.004, 0.04);
        let bounded = raw.clamp_length_max((5600. * step).min(132.));
        self.smooth += bounded;
        let turn = self.smooth * (1. - (-step * 95.).exp());
        self.smooth -= turn;
        if self.smooth.length_squared() < 0.0001 {
            self.smooth = Vec2::ZERO;
        }
        turn
    }
}
#[test]
fn look_discards_warps_and_keeps_short_motion() {
    let mut filter = Look::default();
    let mut total = filter.filter(pt(48., -18.), 0.016);
    for _ in 0..10 {
        total += filter.filter(Vec2::ZERO, 0.016);
    }
    assert!(total.distance(pt(48., -18.)) < 0.02);
    for delta in [pt(800., 510.), pt(0., -9000.), Vec2::NAN] {
        assert_eq!(filter.filter(delta, 0.016), Vec2::ZERO);
    }
    assert!(filter.filter(pt(300., 0.), 0.016).length() < 90.);
    assert_eq!(filter.filter(pt(15., 0.), 0.5), Vec2::ZERO);
}
fn pointer_locked() -> bool {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        nanhu_status() > 0
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Playing,
    Map,
    Directory,
    Journal,
    Paused,
}
pub struct Controls {
    mode: Mode,
    click_start: Option<Vec2>,
    ignore: std::collections::HashSet<KeyCode>,
    pub mouse: Vec2,
    settling: u8,
    look: Look,
    size: Vec2,
    sensitivity: f32,
    #[cfg(not(target_arch = "wasm32"))]
    drag: bool,
    #[cfg(target_arch = "wasm32")]
    last_status: i32,
}
impl Controls {
    pub fn new(preview: bool) -> Self {
        #[cfg(target_os = "windows")]
        macroquad::miniquad::window::set_ime_enabled(false);
        let mut c = Self {
            mode: Mode::Paused,
            click_start: None,
            ignore: Default::default(),
            mouse: Vec2::ZERO,
            settling: 2,
            look: Look::default(),
            size: Vec2::ZERO,
            sensitivity: 1.,
            #[cfg(not(target_arch = "wasm32"))]
            drag: false,
            #[cfg(target_arch = "wasm32")]
            last_status: 0,
        };
        if !preview {
            if !cfg!(target_arch = "wasm32") && focused() {
                c.mode = Mode::Playing;
            }
            c.apply();
        }
        c
    }
    pub fn down(&self, k: KeyCode) -> bool {
        is_key_down(k) && !self.ignore.contains(&k)
    }
    fn dragging(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            self.last_status == 2
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.drag
        }
    }
    pub fn attack_pressed(&self) -> bool {
        if self.dragging() {
            self.click_start.is_some() && is_mouse_button_released(MouseButton::Left)
        } else {
            is_mouse_button_pressed(MouseButton::Left)
        }
    }
    pub fn journal(&self) -> bool {
        self.mode == Mode::Journal
    }
    pub fn paused(&self) -> bool {
        self.mode == Mode::Paused
    }
    fn apply(&mut self) {
        let grab = self.mode == Mode::Playing;
        #[cfg(target_arch = "wasm32")]
        let grab = grab && unsafe { nanhu_status() == 1 };
        #[cfg(not(target_arch = "wasm32"))]
        let grab = grab && !self.drag;
        set_cursor_grab(grab);
        self.look = Look::default();
        self.size = pt(screen_width(), screen_height());
        show_mouse(!grab);
        self.settling = 2;
        self.click_start = None;
        self.ignore = get_keys_down();
        self.mouse = Vec2::ZERO;
        #[cfg(target_arch = "wasm32")]
        unsafe {
            nanhu_mode(match self.mode {
                Mode::Paused => 0,
                Mode::Playing => 1,
                Mode::Map => 2,
                Mode::Directory => 3,
                Mode::Journal => 4,
            });
        }
        clear_input_queue();
    }
    pub fn update(&mut self, g: &mut Game, hide: &mut bool, scene: &Scene) {
        let prev = self.mode;
        self.ignore
            .retain(|k| is_key_down(*k) && !is_key_pressed(*k));
        let click = is_mouse_button_pressed(MouseButton::Left);
        let esc = is_key_pressed(KeyCode::Escape);
        let m = is_key_pressed(KeyCode::M);
        if !focused() {
            self.mode = Mode::Paused;
        } else {
            match self.mode {
                Mode::Paused => {
                    if pointer_locked()
                        && (cfg!(target_arch = "wasm32") || click || is_key_pressed(KeyCode::Enter))
                    {
                        self.mode = Mode::Playing;
                    }
                }
                Mode::Journal => {
                    if esc || is_key_pressed(KeyCode::F2) || g.journal_input(click) {
                        self.mode = Mode::Playing;
                    }
                }
                Mode::Map | Mode::Directory => {
                    let mut close = m || esc;
                    if is_key_pressed(KeyCode::L) {
                        if g.directory {
                            close = true;
                        } else {
                            g.directory = true;
                            self.mode = Mode::Directory;
                        }
                    }
                    if let Some(i) = guide::shortcut() {
                        g.visit(i, true);
                        close = true;
                    }
                    if click {
                        let (mid, k) = map_rect();
                        let cursor: Vec2 = mouse_position().into();
                        let choice = (0..STOPS.len())
                            .filter(|&i| !g.trial || g.visited & (1 << i) == 0)
                            .filter_map(|i| {
                                let delta = cursor - marker(i, mid, k);
                                let label_x = if left_label(i) { -delta.x } else { delta.x };
                                let w = STOPS[i].0.chars().count() as f32 * 15. + 28.;
                                (delta.length() < 15.
                                    || ((12. ..w).contains(&label_x) && delta.y.abs() < 13.))
                                    .then_some((delta.length_squared(), i))
                            })
                            .min_by(|a, b| a.0.total_cmp(&b.0));
                        if let Some((i, fast)) = guide::pick(g, cursor) {
                            g.visit(i, fast);
                            close = true;
                        } else if let Some(i) =
                            zhiyuan::pick(cursor).or_else(|| guide::map_place(cursor))
                        {
                            g.visit(i, false);
                            close = true;
                        } else if let Some((_, i)) = choice {
                            g.select_stop(i);
                            close = true;
                        }
                    }
                    if is_key_pressed(KeyCode::Z) {
                        g.visit_zhiyuan();
                        close = true;
                    }
                    if close {
                        self.mode = Mode::Playing;
                    }
                }
                Mode::Playing => {
                    if is_key_pressed(KeyCode::F2) && g.can_travel() && !g.trial {
                        self.mode = Mode::Journal;
                        *hide = false;
                    } else if (m || is_key_pressed(KeyCode::L)) && g.can_travel() {
                        g.wildlife.watching = false;
                        g.directory = is_key_pressed(KeyCode::L);
                        self.mode = if g.directory {
                            Mode::Directory
                        } else {
                            Mode::Map
                        };
                        *hide = false;
                    } else if esc || !pointer_locked() {
                        self.mode = Mode::Paused;
                    } else {
                        if is_key_pressed(KeyCode::H) {
                            *hide = !*hide;
                        }
                        let size = pt(screen_width(), screen_height());
                        if size != self.size {
                            self.look = Look::default();
                            self.size = size;
                            self.settling = 2;
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        let raw = {
                            if is_key_pressed(KeyCode::V) {
                                self.drag = !self.drag;
                                self.apply();
                                g.say(
                                    if self.drag {
                                        "按住左键拖动视角"
                                    } else {
                                        "鼠标锁定"
                                    }
                                    .into(),
                                );
                            }
                            if self.drag {
                                if is_mouse_button_pressed(MouseButton::Left)
                                    || !is_mouse_button_down(MouseButton::Left)
                                {
                                    self.look = Look::default();
                                    Vec2::ZERO
                                } else {
                                    -mouse_delta_position() * size * 0.5
                                }
                            } else {
                                self.look.sample()
                            }
                        };
                        #[cfg(target_arch = "wasm32")]
                        let raw = {
                            let status = unsafe { nanhu_status() };
                            if self.last_status != status {
                                self.last_status = status;
                                self.look = Look::default();
                                self.settling = 2;
                            }
                            self.look.sample()
                        };
                        if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::Equal) {
                            self.sensitivity = (self.sensitivity
                                + if is_key_pressed(KeyCode::Minus) {
                                    -0.1
                                } else {
                                    0.1
                                })
                            .clamp(0.3, 2.);
                            g.say(format!("鼠标灵敏度  {:.0}%", self.sensitivity * 100.));
                        }
                        if self.settling > 0 {
                            self.settling -= 1;
                            self.mouse = Vec2::ZERO;
                        } else {
                            self.mouse = self.look.filter(raw, get_frame_time()) * self.sensitivity;
                        }
                        if self.dragging() {
                            let cursor = Vec2::from(mouse_position());
                            if click {
                                self.click_start = Some(cursor);
                            }
                            if self
                                .click_start
                                .is_some_and(|start| start.distance_squared(cursor) > 25.)
                            {
                                self.click_start = None;
                            }
                        } else {
                            self.click_start = None;
                        }
                        let in_event = g.event_active();
                        g.tick(get_frame_time().min(0.05), scene, self);
                        if is_mouse_button_released(MouseButton::Left) {
                            self.click_start = None;
                        }
                        #[cfg(target_arch = "wasm32")]
                        if in_event != g.event_active() {
                            unsafe {
                                nanhu_event(g.event_active() as i32);
                            }
                        }
                        if in_event && !g.event_active() {
                            *hide = false;
                            self.apply();
                        }
                    }
                }
            }
        }
        g.map = matches!(self.mode, Mode::Map | Mode::Directory);
        if self.mode != prev {
            self.apply();
        }
    }
}
pub fn pause(font: &Font, music: &music::Music) {
    let x = screen_width() / 2.;
    let y = screen_height() / 2.;
    draw_rectangle(
        0.,
        0.,
        screen_width(),
        screen_height(),
        Color::new(0.02, 0.045, 0.08, 0.43),
    );
    panel(x - 193., y - 100., 386., 200., c(0x122336));
    panel(x - 193., y - 100., 386., 3., c(0xfbc641));
    label(
        font,
        "武理人生-南湖   /   暂停",
        x,
        y - 53.,
        24,
        WHITE,
        true,
    );
    label(font, "点击画面继续游戏", x, y - 12., 21, c(0xffcd81), true);
    label(
        font,
        "Y 自动视角    ·    Esc 释放鼠标",
        x,
        y + 24.,
        16,
        c(0xcbd6e1),
        true,
    );
    panel(x - 165., y + 44., 330., 1., c(0x355169));
    let hint = if cfg!(local_track) {
        format!("卓越之歌  {}     P 静音    [ ] 音量", music.status())
    } else {
        "M 地图    ·    R 返回起点    ·    T 切换计时".to_owned()
    };
    label(font, &hint, x, y + 77., 15, c(0xdce7ee), true);
}
