const { invoke } = window.__TAURI__.core;
const $ = id => document.getElementById(id);
const P = {
  potato: [10000, "Sin efectos y monitoreo cada 10 s."],
  low: [5000, "Sin efectos y monitoreo cada 5 s."],
  balanced: [2000, "Interfaz completa y monitoreo cada 2 s."]
};
let timer;
const say = t => $("msg").textContent = t;
const run = (cmd, ok, args) => invoke(cmd, args).then(() => say(ok)).catch(e => say(String(e)));
const gb = b => (b / 1073741824).toFixed(1) + " GB";

async function tick() {
  clearTimeout(timer);
  if (!document.hidden) {
    const s = await invoke("stats");
    const ram = s.used / s.total * 100;
    $("cpu").value = s.cpu; $("cpuT").textContent = Math.round(s.cpu) + "%";
    $("ram").value = ram; $("ramT").textContent = gb(s.used) + " de " + gb(s.total);
    $("proc").textContent = "Roblox: " + gb(s.roblox) + ". Launcher: " + gb(s.own) +
      (s.cpu > 90 ? ". CPU al límite: probable cuello de botella." : ram > 85 ? ". Poca RAM libre: cerrá programas." : "");
  }
  timer = setTimeout(tick, P[$("prof").value][0]);
}
function apply() {
  const v = $("prof").value;
  $("desc").textContent = P[v][1];
  document.body.classList.toggle("fx", v === "balanced");
  tick();
}
$("prof").onchange = () => { apply(); run("save_profile", "Perfil guardado.", { profile: $("prof").value }); };
$("play").onclick = () => run("play", "Abriendo Roblox…", { experience: $("exp").value });
$("boost").onclick = () => run("boost", "Plan de alto rendimiento activado.");
$("restore").onclick = () => run("restore", "Plan anterior restaurado.");
invoke("status").then(p => $("rbx").textContent = p ? "Roblox instalado" : "Roblox no detectado");
invoke("load_profile").then(v => { $("prof").value = P[v] ? v : "balanced"; apply(); });
