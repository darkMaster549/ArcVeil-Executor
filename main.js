const { invoke } = window.__TAURI__.tauri;
const { appWindow } = window.__TAURI__.window;

const s = document.getElementById('s');

document.getElementById('m').onclick = () => appWindow.minimize();
document.getElementById('x').onclick = () => appWindow.close();

document.getElementById('a').onclick = async (e) => {
    try {
        await invoke('a');
        e.target.textContent = "Attached";
        e.target.style.color = "#22c55e";
    } catch {
        alert("Failed. Is Roblox open?");
    }
};

document.getElementById('e').onclick = async () => {
    let v = s.value.trim();
    if (!v) return;
    try {
        await invoke('e', { s: v });
    } catch {
        alert("Execution failed.");
    }
};

document.getElementById('c').onclick = () => s.value = '';
