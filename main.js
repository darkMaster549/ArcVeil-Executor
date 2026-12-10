const { invoke } = window.__TAURI__.tauri;
const { appWindow } = window.__TAURI__.window;
const { listen } = window.__TAURI__.event;

const s = document.getElementById('s');

document.getElementById('m').onclick = () => appWindow.minimize();
document.getElementById('x').onclick = () => appWindow.close();

document.getElementById('a').onclick = async (e) => {
    try {
        await invoke('plugin:event|emit', { event: 'tauri://ipc', payload: { cmd: 'inject' } });
        e.target.textContent = "Attached";
        e.target.style.color = "#22c55e";
    } catch (err) {
        console.error(err);
        alert("Failed. Is Roblox open?");
    }
};

document.getElementById('e').onclick = async () => {
    let v = s.value.trim();
    if (!v) return;
    try {
        await invoke('plugin:event|emit', { event: 'tauri://ipc', payload: { cmd: 'run', s: v } });
    } catch (err) {
        console.error(err);
        alert("Execution failed.");
    }
};

document.getElementById('c').onclick = () => s.value = '';
