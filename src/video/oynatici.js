// Video sayfasında yalnızca oynatıcıyı gösterir ve durumunu Rablet'e bildirir. Reklamsız oynatır.
(() => {
  if (window.top !== window || location.hostname !== "www.youtube.com" || window.__rablet) return;
  const yolla = o => window.chrome.webview.postMessage(JSON.stringify(o));
  // Reklam listesi oynatıcıya ulaşmadan yanıttan çıkarılır.
  const ayikla = o => {
    if (o && typeof o === "object") for (const q of [o, o.playerResponse]) if (q && typeof q === "object") for (const k of ["adPlacements", "playerAds", "adSlots", "adBreakHeartbeatParams"]) if (k in q) delete q[k];
    return o;
  };
  let ilk;
  Object.defineProperty(window, "ytInitialPlayerResponse", { configurable: true, get: () => ilk, set: o => { ilk = ayikla(o); } });
  const coz = JSON.parse;
  JSON.parse = function () { return ayikla(coz.apply(this, arguments)); };
  const json = Response.prototype.json;
  Response.prototype.json = function () { return json.call(this).then(ayikla); };
  // Yine de başlayan reklam sessizce sonuna sarılır.
  let sustu = false;
  setInterval(() => {
    const q = document.getElementById("movie_player"), x = q?.querySelector("video");
    if (!x) return;
    if (q.classList.contains("ad-showing")) {
      if (!x.muted) x.muted = sustu = true;
      if (isFinite(x.duration) && x.duration > 0 && x.currentTime < x.duration - 0.2) x.currentTime = x.duration;
      q.querySelector(".ytp-skip-ad-button,.ytp-ad-skip-button,.ytp-ad-skip-button-modern")?.click();
    } else if (sustu) x.muted = sustu = false;
  }, 100);
  const css = `
    html,body,ytd-app{background:#000!important;overflow:hidden!important}
    #masthead-container,#secondary,#below,#guide,tp-yt-app-drawer,ytd-mini-guide-renderer,ytd-miniplayer,#chat{visibility:hidden!important}
    .ytp-ad-overlay-container,.ytp-ad-image-overlay,.ytp-suggested-action{display:none!important}
    #movie_player{position:fixed!important;inset:0!important;width:100vw!important;height:100vh!important;z-index:2147483000!important;background:#000!important;border-radius:0!important}
    #movie_player .ytp-fullscreen-button,#movie_player .ytp-size-button,#movie_player .ytp-miniplayer-button{display:none!important}`;
  const giydir = () => {
    if (location.pathname !== "/watch" || !document.head) return;
    if (!document.getElementById("rablet-css")) {
      const s = document.createElement("style");
      s.id = "rablet-css";
      s.textContent = css;
      document.head.appendChild(s);
      window.dispatchEvent(new Event("resize"));
    }
  };
  const p = () => document.getElementById("movie_player");
  const v = () => document.querySelector("#movie_player video");
  let bitti = "", hiz = 0, kesik = 0;
  window.__rablet = {
    oynat() { const x = v(); if (x) x.paused ? x.play() : x.pause(); setTimeout(bildir, 120); },
    dur() { v()?.pause(); setTimeout(bildir, 120); },
    git(t) { p()?.seekTo?.(t, true); bitti = ""; setTimeout(bildir, 200); },
    atla(d) { const q = p(); if (q?.getCurrentTime) this.git(Math.max(0, q.getCurrentTime() + d)); },
    kare() {
      const x = v();
      try {
        const c = document.createElement("canvas");
        [c.width, c.height] = [x.videoWidth, x.videoHeight];
        c.getContext("2d").drawImage(x, 0, 0);
        yolla({ s: "kare", kare: c.toDataURL("image/jpeg", 0.93).split(",")[1] || "" });
      } catch (e) { yolla({ s: "kare", kare: "" }); }
    },
    hiz(h) { hiz = h; p()?.setPlaybackRate?.(h); },
  };
  function bildir() {
    giydir();
    const q = p(), x = v();
    if (!q?.getPlayerState || !x) return;
    const id = q.getVideoData?.()?.video_id || "", reklam = q.classList.contains("ad-showing");
    // Sıradakini Rablet seçer; YouTube kendi önerisine geçmesin.
    const oto = q.querySelector('.ytp-autonav-toggle-button[aria-checked="true"]');
    if (oto) oto.click();
    if (hiz && !reklam && q.getPlaybackRate() !== hiz) q.setPlaybackRate(hiz);
    hiz = 0;
    const hata = q.querySelector(".ytp-error");
    const durum = q.getPlayerState();
    if (hata && hata.offsetParent !== null && durum < 1) { if (++kesik === 3) yolla({ id, s: "hata", m: (hata.innerText || "").trim().split("\n")[0] }); return; }
    kesik = 0;
    if (reklam) return yolla({ id, s: "reklam" });
    if (durum === 0) { if (bitti !== id) { bitti = id; yolla({ id, s: "bitti", t: q.getDuration(), d: q.getDuration() }); } return; }
    if (durum === 1) bitti = "";
    yolla({ id, s: durum === 1 || durum === 3 ? "oynuyor" : "durdu", t: q.getCurrentTime() || 0, d: q.getDuration() || 0, h: q.getPlaybackRate(), n: q.getVideoData()?.title || "" });
  }
  document.addEventListener("ended", () => setTimeout(bildir, 0), true);
  document.addEventListener("DOMContentLoaded", giydir);
  setInterval(bildir, 500);
})();
