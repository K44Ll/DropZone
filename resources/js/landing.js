const menuToggle = document.querySelector('.menu-toggle');
const menu = document.querySelector('#main-menu');

menuToggle?.addEventListener('click', () => {
    const isOpen = menu?.classList.toggle('is-open') ?? false;
    menuToggle.setAttribute('aria-expanded', String(isOpen));
});

const dropZone = document.querySelector('#drop-zone');
const fileInput = document.querySelector('#file-input');
const fileList = document.querySelector('#file-list');

const formatBytes = (bytes) => {
    if (bytes === 0) return '0 B';
    const units = ['B', 'KB', 'MB', 'GB'];
    const index = Math.floor(Math.log(bytes) / Math.log(1024));
    return `${(bytes / 1024 ** index).toFixed(index ? 1 : 0)} ${units[index]}`;
};

const renderFiles = (files) => {
    if (!fileList) return;
    fileList.innerHTML = [...files].slice(0, 4).map((file) => `
        <div class="file-item"><span>${file.name}</span><small>${formatBytes(file.size)}</small></div>
    `).join('');
};

fileInput?.addEventListener('change', (event) => renderFiles(event.target.files));
dropZone?.addEventListener('click', (event) => {
    if (event.target.tagName !== 'LABEL') fileInput?.click();
});
dropZone?.addEventListener('keydown', (event) => {
    if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); fileInput?.click(); }
});
['dragenter', 'dragover'].forEach((eventName) => dropZone?.addEventListener(eventName, (event) => { event.preventDefault(); dropZone.classList.add('is-dragging'); }));
['dragleave', 'drop'].forEach((eventName) => dropZone?.addEventListener(eventName, (event) => { event.preventDefault(); dropZone.classList.remove('is-dragging'); }));
dropZone?.addEventListener('drop', (event) => renderFiles(event.dataTransfer.files));
