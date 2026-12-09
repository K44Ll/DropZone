const formatBytes = (bytes) => {
    if (bytes === 0) return '0 B';
    const units = ['B', 'KB', 'MB', 'GB'];
    const index = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
    return `${(bytes / 1024 ** index).toFixed(index ? 1 : 0)} ${units[index]}`;
};

const fileInput = document.querySelector('#file');
const fileName = document.querySelector('#file-name');

fileInput?.addEventListener('change', () => {
    const file = fileInput.files?.[0];
    if (file && fileName) fileName.textContent = `${file.name} · ${formatBytes(file.size)}`;
});

document.querySelectorAll('[data-copy]').forEach((button) => {
    button.addEventListener('click', async () => {
        const value = button.dataset.copy;
        if (!value) return;
        try {
            await navigator.clipboard.writeText(value);
            const original = button.textContent;
            button.textContent = '✓';
            setTimeout(() => {
                button.textContent = original;
            }, 1500);
        } catch {
            // Clipboard access can be denied by the browser; the link stays visible in the row.
        }
    });
});
