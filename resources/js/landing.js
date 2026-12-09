const menuToggle = document.querySelector('.menu-toggle');
const menu = document.querySelector('#main-menu');
const menuLabel = menuToggle?.querySelector('.sr-only');

const setMenuOpen = (open) => {
    menu?.classList.toggle('is-open', open);
    menuToggle?.setAttribute('aria-expanded', String(open));
    if (menuLabel) menuLabel.textContent = open ? 'Fechar menu' : 'Abrir menu';
};

menuToggle?.addEventListener('click', () => setMenuOpen(!menu?.classList.contains('is-open')));
menu?.querySelectorAll('a').forEach((link) => link.addEventListener('click', () => setMenuOpen(false)));
document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') setMenuOpen(false);
});
document.addEventListener('click', (event) => {
    if (!menu?.classList.contains('is-open')) return;
    if (menu.contains(event.target) || menuToggle?.contains(event.target)) return;
    setMenuOpen(false);
});

const dropZone = document.querySelector('#drop-zone');
const fileInput = document.querySelector('#file-input');
const fileList = document.querySelector('#file-list');

const formatBytes = (bytes) => {
    if (bytes === 0) return '0 B';
    const units = ['B', 'KB', 'MB', 'GB'];
    const index = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
    return `${(bytes / 1024 ** index).toFixed(index ? 1 : 0)} ${units[index]}`;
};

const renderFiles = (files) => {
    if (!fileList) return;
    fileList.replaceChildren();
    [...files].slice(0, 4).forEach((file) => {
        const item = document.createElement('div');
        item.className = 'file-item';
        const name = document.createElement('span');
        name.textContent = file.name;
        const size = document.createElement('small');
        size.textContent = formatBytes(file.size);
        item.append(name, size);
        fileList.append(item);
    });
};

const selectFiles = (files) => {
    if (fileInput && files) {
        const transfer = new DataTransfer();
        [...files].forEach((file) => transfer.items.add(file));
        fileInput.files = transfer.files;
    }
    renderFiles(files ?? []);
};

fileInput?.addEventListener('change', () => renderFiles(fileInput.files));
dropZone?.addEventListener('click', (event) => {
    if (event.target.closest('label')) return;
    fileInput?.click();
});
dropZone?.addEventListener('keydown', (event) => {
    if (event.key === 'Enter' || event.key === ' ') {
        event.preventDefault();
        fileInput?.click();
    }
});
['dragenter', 'dragover'].forEach((eventName) =>
    dropZone?.addEventListener(eventName, (event) => {
        event.preventDefault();
        dropZone.classList.add('is-dragging');
    }),
);
['dragleave', 'drop'].forEach((eventName) =>
    dropZone?.addEventListener(eventName, (event) => {
        event.preventDefault();
        dropZone.classList.remove('is-dragging');
    }),
);
dropZone?.addEventListener('drop', (event) => selectFiles(event.dataTransfer?.files));
