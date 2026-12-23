// 모든 소리는 WebAudio로 즉석에서 만든다.
const Snd = {
  ctx: null, on: true,
  init() {
    if (this.ctx) { this.ctx.resume(); return; }
    try {
      const c = this.ctx = new (window.AudioContext || window.webkitAudioContext)();
      this.out = c.createGain(); this.out.gain.value = this.on ? .5 : 0; this.out.connect(c.destination);
      const n = c.createBuffer(1, c.sampleRate, c.sampleRate), d = n.getChannelData(0);
      for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
      this.noise = n; this.pad();
    } catch (e) { this.ctx = null; }
  },
  toggle() { this.on = !this.on; if (this.ctx) this.out.gain.value = this.on ? .5 : 0; return this.on; },
  burst(freq, dur, vol, type = 'lowpass', delay = 0) {
    if (!this.ctx) return;
    const c = this.ctx, t = c.currentTime + delay, s = c.createBufferSource(), f = c.createBiquadFilter(), g = c.createGain();
    s.buffer = this.noise; f.type = type; f.frequency.setValueAtTime(freq, t); f.frequency.exponentialRampToValueAtTime(Math.max(60, freq * .2), t + dur);
    g.gain.setValueAtTime(vol, t); g.gain.exponentialRampToValueAtTime(.001, t + dur);
    s.connect(f); f.connect(g); g.connect(this.out); s.start(t, Math.random() * .5); s.stop(t + dur);
  },
  tone(freq, to, dur, vol, type = 'sine', delay = 0) {
    if (!this.ctx) return;
    const c = this.ctx, t = c.currentTime + delay, o = c.createOscillator(), g = c.createGain();
    o.type = type; o.frequency.setValueAtTime(freq, t); o.frequency.exponentialRampToValueAtTime(to, t + dur);
    g.gain.setValueAtTime(.0001, t); g.gain.linearRampToValueAtTime(vol, t + .01); g.gain.exponentialRampToValueAtTime(.0001, t + dur);
    o.connect(g); g.connect(this.out); o.start(t); o.stop(t + dur + .02);
  },
  pad() {
    const c = this.ctx, g = c.createGain(), f = c.createBiquadFilter(), l = c.createOscillator(), lg = c.createGain();
    f.type = 'lowpass'; f.frequency.value = 420; g.gain.value = .05; l.frequency.value = .06; lg.gain.value = 180; l.connect(lg); lg.connect(f.frequency); l.start();
    [110, 164.8, 220.6, 277.2, 329].forEach(v => { const o = c.createOscillator(); o.type = 'triangle'; o.frequency.value = v; o.connect(f); o.start(); });
    f.connect(g); g.connect(this.out);
  },
  shot(q) { this.burst(q ? 900 : 2600, q ? .1 : .2, q ? .25 : .55); if (!q) this.tone(150, 45, .13, .4, 'triangle'); },
  far(d) { this.burst(1500, .16, Math.max(.05, .35 - d / 180)); },
  hit(h) { this.tone(h ? 1500 : 950, h ? 1100 : 700, .06, .22, 'square'); },
  kill() { this.tone(520, 390, .5, .2); this.tone(392, 294, .9, .16, 'sine', .14); this.tone(1320, 1760, .12, .1, 'triangle', .4); },
  hurt() { this.tone(170, 70, .16, .4, 'sawtooth'); },
  click() { this.burst(3500, .04, .3, 'highpass'); },
  reload() { this.click(); this.burst(2500, .05, .3, 'highpass', .45); this.burst(1800, .07, .35, 'highpass', .95); },
  flare() { this.burst(5000, 1.4, .22, 'bandpass'); this.tone(500, 1500, .5, .08); },
  plane() { this.tone(70, 105, 2.6, .28, 'sawtooth'); this.burst(500, 2.6, .22); },
  gift() { [523, 659, 784].forEach((f, i) => this.tone(f, f, .3, .12, 'triangle', i * .09)); }
};
