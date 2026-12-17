async function loadLogs() {
  if (!CURRENT) return;
  const r = await api("/api/logs?bot_id=" + encodeURIComponent(CURRENT) + "&limit=50");
  if (r.error) return;

  const el = document.getElementById("logs");
  el.textContent = (r.logs || []).map(l => `[${l.level}] ${l.msg}`).join("\n");
  el.scrollTop = el.scrollHeight;

  for (const l of (r.logs || [])) {
    if (!l.msg || !l.msg.includes('"data":"')) continue;
    const m = l.msg.match(/"data":"([^"]+)"/);
    if (!m) continue;

    if (l.msg.includes('"screenshot"') || l.msg.includes('"screenshot_region"')) {
      const img = document.getElementById("live-screen");
      img.src = "data:image/png;base64," + m[1];
      img.style.display = "block";
    } else if (l.msg.includes('"webcam_photo"')) {
      const img = document.getElementById("live-camera");
      img.src = "data:image/jpeg;base64," + m[1];
      img.style.display = "block";
    }
    break;
  }
}
