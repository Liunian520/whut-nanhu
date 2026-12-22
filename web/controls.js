(() => {
  const screen = document.getElementById('glcanvas');
  const message = document.getElementById('message');
  const music = document.getElementById('song');
  let starting = false, blocked = false, silent = false;
  music.volume = 0;
  // Give the canvas an accessible description of actual media playback.
  for (const [event, state] of [['playing','播放中'], ['pause','已暂停'], ['error','音频不可用']]) {
    music.addEventListener(event, () => screen.setAttribute('aria-label', '武理人生-南湖游戏，卓越之歌' + state));
  }
  function playSong(gesture = false) {
    if (gesture) blocked = false;
    if (!music.src || !active() || !music.paused || starting || blocked || music.error) return;
    starting = true;
    try {
      Promise.resolve(music.play()).catch(e => {
        if (e.name !== 'AbortError') blocked = true;
      }).finally(() => { starting = false; });
    } catch {
      blocked = true;
      starting = false;
    }
  }
  function pauseSong() {
    if (music.volume !== 0) music.volume = 0;
    if (!music.paused) music.pause();
  }
  let mode = -1, eventActive = false, drag = false, last = null, pending = false, serial = 0;
  let dx = 0, dy = 0, preferDrag = false, resumeLock = false;
  const locked = () => document.pointerLockElement === screen;
  const active = () => document.hasFocus() && !document.hidden;
  function reset() { dx = dy = 0; last = null; }
  function updateCursor() {
    screen.style.cursor = mode !== 1 ? 'default' : drag ? (last ? 'grabbing' : 'grab') : 'none';
    message.textContent = mode === 1 && drag && !eventActive ? '左键拖动视角　·　V 尝试锁定　·　Esc 暂停' : '';
  }
  function fallback(id) {
    if (!pending || id !== serial || !active() || locked()) return;
    pending = false;
    drag = true;
    reset();
    updateCursor();
  }
  function request() {
    screen.focus({preventScroll:true});
    // Unlock audio on the actual gesture, before requesting pointer lock.
    if (mode === 0 && !silent) playSong(true);
    if (locked() || pending || drag) return;
    if (preferDrag) { drag = true; reset(); updateCursor(); return; }
    const id = ++serial;
    pending = true;
    reset();
    try {
      const result = screen.requestPointerLock();
      result?.catch(() => fallback(id));
      // Older implementations may return void, with no event for a denied lock.
      setTimeout(() => fallback(id), 450);
    } catch { fallback(id); }
  }
  function leave() {
    ++serial;
    pending = drag = false;
    reset();
    if (locked()) document.exitPointerLock();
    updateCursor();
  }
  window.addEventListener('blur', () => { pauseSong(); leave(); });
  window.addEventListener('pagehide', pauseSong);
  window.addEventListener('resize', reset);
  document.addEventListener('visibilitychange', () => { if(document.hidden) { pauseSong(); leave(); } });
  document.addEventListener('pointerlockerror', () => fallback(serial));
  document.addEventListener('pointerlockchange', () => {
    reset();
    if (locked()) {
      if (!pending || !active() || (mode >= 2 && !resumeLock)) return leave();
      pending = drag = false;
    }
    updateCursor();
  });
  function add(x, y) {
    if (Number.isFinite(x) && Number.isFinite(y) && x*x+y*y < 240*240) {
      dx += x; dy += y;
    }
  }
  screen.addEventListener('contextmenu', e => e.preventDefault());
  screen.addEventListener('mousedown', e => {
    if (e.button !== 0) return;
    screen.focus({preventScroll:true});
    if (mode === 0) request();
    else if (mode === 1 && drag) {
      last = [e.clientX, e.clientY];
      updateCursor();
    }
  });
  window.addEventListener('mouseup', () => {
    if (last) { last = null; updateCursor(); }
  });
  window.addEventListener('mousemove', e => {
    if (mode !== 1 || !active()) return;
    if (locked()) add(e.movementX,e.movementY);
    else if (drag && last && (e.buttons & 1)) {
      add(e.clientX-last[0], e.clientY-last[1]);
      last = [e.clientX,e.clientY];
    }
  },true);
  screen.addEventListener('keydown', e => {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    if (mode === 1 && e.code === 'KeyV' && !e.repeat && !pending) {
      reset();
      if (locked()) {
        preferDrag = drag = true;
        document.exitPointerLock();
      } else {
        preferDrag = drag = false;
        request();
      }
      updateCursor();
    }
    const leavingMap = (mode === 2 || mode === 3) &&
      (/^(KeyM|KeyU|KeyZ|Digit[0-9])$/.test(e.code) || (mode === 3 && e.code === 'KeyL'));
    const leavingJournal = mode === 4 && (e.code === 'F2' || e.code === 'Enter' || e.code === 'Backspace');
    if ((leavingMap || leavingJournal) && resumeLock && !e.repeat) {
      // The key gesture is needed to request capture again on browsers.
      request();
    }
    if (e.code === 'Enter' && mode === 0) request();
    if ((e.code === 'KeyP' || e.code === 'BracketRight') && mode > 0 && music.paused) playSong(true);
    if (/^(Key[WASDQEMHFCRTBVZXGLPKIJNYOU]|F2|Backspace|BracketLeft|BracketRight|Digit[0-9]|Space|Enter|Tab|Arrow\w+|Shift\w+|Minus|Equal)$/.test(e.code)) e.preventDefault();
  },true);
  miniquad_add_plugin({
    name:'nanhu', version:1, register_plugin({env}) {
      env.sapp_set_cursor_grab = () => {};
      const recordKey = 'nanhu.records.v1';
      env.nanhu_record = i => {
        try {
          const row = JSON.parse(window.localStorage.getItem(recordKey));
          if (Array.isArray(row) && row.length === 3 && row.every(n =>
              Number.isInteger(n) && n >= 0 && n <= 8640000)) return row[i] || 0;
        } catch { /* Storage may be disabled. Keep playing in memory. */ }
        return 0;
      };
      env.nanhu_store = (badges, lap, trial) => {
        try { window.localStorage.setItem(recordKey, JSON.stringify([badges, lap, trial])); }
        catch { /* The in-memory record is still valid. */ }
      };
      env.nanhu_music = (gain, enabled = 1) => {
        if (!enabled) return 0;
        if (!music.src) music.src = './zhuoyue.mp3';
        if (mode > 0) silent = gain <= 0;
        if (!active() || mode <= 0 || silent) {
          if (!(pending && mode === 0 && active())) pauseSong();
        } else {
          const level = Math.max(0, Math.min(0.3, gain));
          if (music.volume !== level) music.volume = level;
          playSong();
        }
        return music.error || blocked ? 0 : 1;
      };
      env.nanhu_status = () => !active() ? -1 : locked() && !drag ? 1 : drag || (pending && mode === 1) ? 2 : 0;
      env.nanhu_dx = () => {const x=dx; dx=0; return x;};
      env.nanhu_dy = () => {const y=dy; dy=0; return y;};
      env.nanhu_event = active => {
        eventActive = Boolean(active);
        reset();
        updateCursor();
      };
      env.nanhu_mode = value => {
        const prev = mode;
        if (value >= 2 && prev < 2) resumeLock = locked() && !drag;
        mode = value;
        if (mode === 0) pauseSong();
        screen.dataset.mode = ['paused','playing','map','map','journal'][mode];
        reset();
        if (mode !== 1) leave();
        else {
          // A map can close between browser gestures. Never fight the user's Esc.
          if (prev >= 2 && !locked() && !pending) drag = true;
          updateCursor();
        }
      };
    }
  });
  const fail = () => {message.textContent = '游戏加载失败，请检查浏览器和游戏文件后刷新。';};
  window.addEventListener('error', fail);
  window.addEventListener('unhandledrejection', fail);
  if (location.protocol === 'file:') message.textContent='请通过网页服务器打开游戏';
  else load('./nanhu.wasm?v=117-journal');
})();
