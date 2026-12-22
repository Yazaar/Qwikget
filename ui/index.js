let currentSource = '';
let currentPath = '';
let downloadTarget = null;
let sourceVideoDuration = null;

const signinPanel = document.getElementById('signin-panel');
const signinForm = document.getElementById('signin-form');
const signinError = document.getElementById('signin-error');
const list = document.getElementById('file-list');
const pathLabel = document.getElementById('current-path-value');
const parentButton = document.getElementById('to-parent-path');
const playerPanel = document.getElementById('player-panel');
const player = document.getElementById('video-player');
const imagePlayer = document.getElementById('image-player');
const playerTitle = document.getElementById('player-title');
const downloadDialog = document.getElementById('download-dialog');
const downloadForm = document.getElementById('download-form');
const encodingMode = document.getElementById('encoding-mode');
const transcodeCheckbox = document.getElementById('transcode-checkbox');
const sourceMetadataVideo = document.getElementById('source-metadata-video');
const previewVideo = document.getElementById('crop-preview-video');
const previewSlider = document.getElementById('preview-position-slider');
const previewLength = document.getElementById('preview-length');
const previewPosition = document.getElementById('preview-position');
const previewStatus = document.getElementById('preview-status');

async function loadFiles() {
    list.innerHTML = '<p class="message">Loading…</p>';
    pathLabel.textContent = currentSource
        ? `${currentSource}${currentPath ? ` / ${currentPath}` : ''}`
        : 'All sources';
    parentButton.disabled = !currentSource && !currentPath;

    try {
        const response = await fetch('/api/list', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
                source: currentSource,
                path: currentPath
            })
        });

        if (response.status === 401) {
            showSignIn('Your session has expired. Please sign in again.');
            return;
        }
        const data = await response.json();
        if (!response.ok) {
            throw new Error(data.error?.message || 'Could not load this location.');
        }

        renderFiles(data.items);
    } catch (error) {
        list.innerHTML = '';
        const message = document.createElement('p');
        message.className = 'message error';
        message.textContent = error.message || 'Could not load this location.';
        list.appendChild(message);
    }
}

function showSignIn(message = '') {
    player.pause();
    player.removeAttribute('src');
    imagePlayer.removeAttribute('src');
    playerPanel.hidden = true;
    signinPanel.hidden = false;
    document.getElementById('filebrowser').hidden = true;
    signinError.textContent = message;
}

async function signIn(event) {
    event.preventDefault();
    signinError.textContent = '';

    try {
        const response = await fetch('/api/login', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
                username: document.getElementById('signin-username').value,
                password: document.getElementById('signin-password').value
            })
        });
        const data = await response.json();
        if (!response.ok) {
            throw new Error(data.error?.message || 'Could not sign in.');
        }

        document.getElementById('signin-password').value = '';
        signinPanel.hidden = true;
        document.getElementById('filebrowser').hidden = false;
        await loadFiles();
    } catch (error) {
        signinError.textContent = error.message || 'Could not sign in.';
    }
}

async function initialize() {
    try {
        const response = await fetch('/api/session');
        if (response.ok) {
            signinPanel.hidden = true;
            document.getElementById('filebrowser').hidden = false;
            await loadFiles();
        } else if (response.status === 401) {
            showSignIn();
        } else {
            showSignIn('Could not check your sign-in session.');
        }
    } catch (error) {
        showSignIn('Could not connect to the server.');
    }
}

async function signOut() {
    try {
        const response = await fetch('/api/logout', { method: 'POST' });
        if (!response.ok) throw new Error('Could not sign out.');
        currentSource = '';
        currentPath = '';
        showSignIn('You have signed out.');
    } catch (error) {
        const message = document.createElement('p');
        message.className = 'message error';
        message.textContent = error.message || 'Could not sign out.';
        list.prepend(message);
    }
}

function createFileIcon(isFolder) {
    const icon = document.createElement('span');
    icon.className = `icon ${isFolder ? 'folder-icon' : 'file-icon'}`;
    icon.setAttribute('aria-hidden', 'true');
    icon.textContent = isFolder ? '▰' : '▤';
    return icon;
}

function renderFiles(items) {
    list.innerHTML = '';

    if (items.length === 0) {
        const empty = document.createElement('p');
        empty.className = 'message';
        empty.textContent = currentSource ? 'This folder is empty.' : 'No sources are configured.';
        list.appendChild(empty);
        return;
    }

    for (const item of items) {
        if (item.entry_type === 'folder') {
            const button = document.createElement('button');
            button.type = 'button';
            button.className = 'file-item folder-row';
            button.append(createFileIcon(true));

            const name = document.createElement('span');
            name.className = 'item-name';
            name.textContent = item.name;

            const hint = document.createElement('span');
            hint.className = 'item-hint';
            hint.textContent = 'Open';
            button.append(name, hint);
            button.addEventListener('click', () => {
                if (!currentSource) {
                    currentSource = item.name;
                    currentPath = '';
                } else {
                    currentPath = currentPath ? `${currentPath}/${item.name}` : item.name;
                }
                loadFiles();
            });
            list.appendChild(button);
            continue;
        }

        const videoFile = /\.(mp4|m4v|mov|mkv|webm|avi|mpeg|mpg|wmv|flv|ts)$/i.test(item.name);
        const imageFile = /\.(jpe?g|png|gif|webp|bmp|avif|tiff?)$/i.test(item.name);
        const row = document.createElement('article');
        row.className = 'file-item file-row';

        if (!videoFile && !imageFile) {
            row.append(createFileIcon(false));
            const name = document.createElement('span');
            name.className = 'item-name';
            name.textContent = item.name;
            row.appendChild(name);
            list.appendChild(row);
            continue;
        }

        const openButton = document.createElement('button');
        openButton.type = 'button';
        openButton.className = 'file-open';
        openButton.append(createFileIcon(false));

        const name = document.createElement('span');
        name.className = 'item-name';
        name.textContent = item.name;
        openButton.appendChild(name);
        openButton.addEventListener('click', () => {
            if (imageFile) {
                openImage(item.name, row);
            } else {
                openVideo(item.name, row);
            }
        });
        row.appendChild(openButton);

        if (imageFile) {
            list.appendChild(row);
            continue;
        }

        const actions = document.createElement('details');
        actions.className = 'file-actions';

        const menuToggle = document.createElement('summary');
        menuToggle.className = 'icon-button menu-toggle';
        menuToggle.setAttribute('aria-label', `Actions for ${item.name}`);
        menuToggle.textContent = '⋯';

        const menu = document.createElement('div');
        menu.className = 'action-menu';

        const openAction = document.createElement('button');
        openAction.type = 'button';
        openAction.textContent = 'Open';
        openAction.addEventListener('click', () => {
            actions.open = false;
            openVideo(item.name, row);
        });

        const downloadAction = document.createElement('button');
        downloadAction.type = 'button';
        downloadAction.textContent = 'Download';
        downloadAction.addEventListener('click', () => {
            actions.open = false;
            showDownloadDialog(item.name);
        });

        menu.append(openAction, downloadAction);
        actions.append(menuToggle, menu);
        row.appendChild(actions);
        list.appendChild(row);
    }
}

function getFilePath(name) {
    return currentPath ? `${currentPath}/${name}` : name;
}

function processUrl(fileName, options) {
    const filePath = getFilePath(fileName)
        .split('/')
        .map(encodeURIComponent)
        .join('/');
    const query = new URLSearchParams(options);
    return `/process/${encodeURIComponent(currentSource)}/${filePath}?${query}`;
}

function openVideo(fileName, row) {
    row.after(playerPanel);
    imagePlayer.removeAttribute('src');
    imagePlayer.hidden = true;
    player.hidden = false;
    playerTitle.textContent = fileName;
    player.src = processUrl(fileName, {});
    playerPanel.hidden = false;
    player.load();
    player.play().catch(() => {});
}

function openImage(fileName, row) {
    row.after(playerPanel);
    player.pause();
    player.removeAttribute('src');
    player.hidden = true;
    imagePlayer.alt = fileName;
    imagePlayer.src = processUrl(fileName, {});
    imagePlayer.hidden = false;
    playerTitle.textContent = fileName;
    playerPanel.hidden = false;
}

function closePlayer() {
    player.pause();
    player.removeAttribute('src');
    player.load();
    player.hidden = false;
    imagePlayer.removeAttribute('src');
    imagePlayer.alt = '';
    imagePlayer.hidden = true;
    playerPanel.hidden = true;
}

function showDownloadDialog(fileName) {
    downloadTarget = fileName;
    document.getElementById('download-filename').textContent = fileName;
    document.getElementById('start-time').value = '';
    document.getElementById('end-time').value = '';
    document.getElementById('crop-x').value = '';
    document.getElementById('crop-y').value = '';
    document.getElementById('crop-width').value = '';
    document.getElementById('crop-height').value = '';
    document.getElementById('resolution').value = '';
    transcodeCheckbox.checked = false;
    document.getElementById('encoding-mode').value = 'crf';
    document.getElementById('crf-value').value = '23';
    document.getElementById('bitrate-value').value = '4M';
    document.getElementById('form-error').textContent = '';
    sourceVideoDuration = null;
    document.getElementById('source-dimensions').textContent = 'Loading dimensions…';
    document.getElementById('source-duration').textContent = 'Loading video details…';
    previewSlider.value = '0';
    previewSlider.max = '0';
    previewSlider.disabled = true;
    previewLength.value = '5';
    previewPosition.textContent = '00:00';
    previewStatus.textContent = 'Choose a time and preview the crop.';
    previewVideo.pause();
    previewVideo.removeAttribute('src');
    previewVideo.load();
    sourceMetadataVideo.src = processUrl(downloadTarget, {});
    updateEncodingFields();
    updateTranscodeOptions();
    downloadDialog.showModal();
}

function parseTime(value) {
    if (!value.trim()) return null;

    const parts = value.trim().split(':');
    if (parts.length > 3 || parts.some(part => part === '' || !/^\d+(\.\d+)?$/.test(part))) {
        throw new Error('Enter time as HH:MM:SS, MM:SS, or seconds.');
    }

    const numbers = parts.map(Number);
    if (numbers.slice(1).some(part => part >= 60)) {
        throw new Error('Minutes and seconds must be less than 60.');
    }

    return numbers.reduce((seconds, part) => seconds * 60 + part, 0);
}

function updateEncodingFields() {
    const useBitrate = encodingMode.value === 'bitrate';
    document.getElementById('crf-setting').hidden = useBitrate;
    document.getElementById('bitrate-setting').hidden = !useBitrate;
}

function updateTranscodeOptions() {
    const options = document.getElementById('transcode-options');
    options.hidden = !transcodeCheckbox.checked;
    if (!transcodeCheckbox.checked) stopPreview();
}

function formatClock(seconds) {
    const total = Math.floor(seconds);
    const hours = Math.floor(total / 3600);
    const minutes = Math.floor((total % 3600) / 60);
    const remainder = total % 60;
    return hours > 0
        ? `${String(hours).padStart(2, '0')}:${String(minutes).padStart(2, '0')}:${String(remainder).padStart(2, '0')}`
        : `${String(minutes).padStart(2, '0')}:${String(remainder).padStart(2, '0')}`;
}

function updatePreviewRange() {
    if (!Number.isFinite(sourceVideoDuration)) return;
    const maxStart = Math.max(0, sourceVideoDuration - Number(previewLength.value));
    previewSlider.max = String(maxStart);
    previewSlider.value = String(Math.min(Number(previewSlider.value), maxStart));
    previewSlider.disabled = false;
    previewPosition.textContent = formatClock(Number(previewSlider.value));
}

function getCropOptions() {
    const fields = [
        ['crop-x', 'crop_x'],
        ['crop-y', 'crop_y'],
        ['crop-width', 'crop_width'],
        ['crop-height', 'crop_height']
    ];
    const values = fields.map(([id]) => document.getElementById(id).value.trim());
    if (values.every(value => value === '')) return {};
    if (values.some(value => value === '')) {
        throw new Error('Enter x, y, width, and height to set a crop.');
    }

    const numbers = values.map(Number);
    if (!numbers.every(Number.isSafeInteger) || numbers[0] < 0 || numbers[1] < 0 || numbers[2] <= 0 || numbers[3] <= 0) {
        throw new Error('Crop x/y must be zero or greater, and width/height must be positive whole pixels.');
    }
    if (sourceMetadataVideo.videoWidth && sourceMetadataVideo.videoHeight &&
        (numbers[0] + numbers[2] > sourceMetadataVideo.videoWidth ||
            numbers[1] + numbers[3] > sourceMetadataVideo.videoHeight)) {
        throw new Error(`Crop must fit inside the source video (${sourceMetadataVideo.videoWidth} × ${sourceMetadataVideo.videoHeight}).`);
    }

    return Object.fromEntries(fields.map(([, key], index) => [key, String(numbers[index])]));
}

function getEncodingOptions() {
    const options = {};
    const resolution = document.getElementById('resolution').value;
    if (resolution) options.res = resolution;
    if (encodingMode.value === 'bitrate') {
        options.bitrate = document.getElementById('bitrate-value').value;
    } else {
        options.crf = document.getElementById('crf-value').value;
    }
    return options;
}

function previewSnippet() {
    try {
        const options = {
            transcode: 'true',
            compatibility_stream: 'true',
            start: previewSlider.value,
            duration: previewLength.value,
            ...getCropOptions(),
            ...getEncodingOptions()
        };
        previewStatus.textContent = 'Transcoding preview…';
        previewVideo.hidden = false;
        previewVideo.src = processUrl(downloadTarget, options);
        previewVideo.load();
        previewVideo.play().catch(() => {
            previewStatus.textContent = 'Preview ready. Press play to view it.';
        });
    } catch (error) {
        previewStatus.textContent = error.message || 'Could not create preview.';
    }
}

function stopPreview() {
    previewVideo.pause();
    previewVideo.removeAttribute('src');
    previewVideo.load();
    previewVideo.hidden = true;
    previewStatus.textContent = 'Choose a time and preview the crop.';
}

encodingMode.addEventListener('change', updateEncodingFields);
transcodeCheckbox.addEventListener('change', updateTranscodeOptions);
previewLength.addEventListener('change', updatePreviewRange);
previewSlider.addEventListener('input', () => {
    previewPosition.textContent = formatClock(Number(previewSlider.value));
});
document.getElementById('render-preview').addEventListener('click', previewSnippet);
downloadDialog.addEventListener('close', () => {
    stopPreview();
    sourceMetadataVideo.removeAttribute('src');
    sourceMetadataVideo.load();
    downloadTarget = null;
});
sourceMetadataVideo.addEventListener('loadedmetadata', () => {
    document.getElementById('source-dimensions').textContent = sourceMetadataVideo.videoWidth && sourceMetadataVideo.videoHeight
        ? `${sourceMetadataVideo.videoWidth} × ${sourceMetadataVideo.videoHeight} px`
        : 'Dimensions unavailable';
    if (Number.isFinite(sourceMetadataVideo.duration)) {
        sourceVideoDuration = sourceMetadataVideo.duration;
        document.getElementById('source-duration').textContent = `Video length: ${formatClock(sourceVideoDuration)}`;
        updatePreviewRange();
    } else {
        document.getElementById('source-duration').textContent = 'Could not read video duration.';
    }
});
sourceMetadataVideo.addEventListener('error', () => {
    if (downloadTarget) {
        document.getElementById('source-duration').textContent = 'Could not load video details.';
        document.getElementById('source-dimensions').textContent = 'Dimensions unavailable';
    }
});
previewVideo.addEventListener('loadeddata', () => {
    previewStatus.textContent = 'Preview ready.';
});
previewVideo.addEventListener('error', () => {
    previewStatus.textContent = 'Preview failed. Check the crop values and try again.';
});

downloadForm.addEventListener('submit', event => {
    event.preventDefault();
    const error = document.getElementById('form-error');
    error.textContent = '';

    try {
        const options = { download: 'true' };
        if (transcodeCheckbox.checked) {
            options.transcode = 'true';

            const startInput = document.getElementById('start-time').value;
            const endInput = document.getElementById('end-time').value;
            const start = parseTime(startInput);
            const end = parseTime(endInput);

            if (start !== null && end !== null && end <= start) {
                throw new Error('End time must be after start time.');
            }
            if (start !== null) options.start = startInput.trim();
            if (end !== null) {
                options.duration = Math.max(0, end - (start || 0)).toFixed(3);
            }

            Object.assign(options, getCropOptions(), getEncodingOptions());
        }

        const link = document.createElement('a');
        link.href = processUrl(downloadTarget, options);
        link.download = '';
        document.body.appendChild(link);
        link.click();
        link.remove();
        downloadDialog.close();
    } catch (exception) {
        error.textContent = exception.message;
    }
});

parentButton.addEventListener('click', () => {
    if (currentPath) {
        currentPath = currentPath.split('/').slice(0, -1).join('/');
    } else {
        currentSource = '';
    }
    loadFiles();
});

document.getElementById('close-player').addEventListener('click', closePlayer);
document.getElementById('close-dialog').addEventListener('click', () => downloadDialog.close());
document.getElementById('cancel-download').addEventListener('click', () => downloadDialog.close());
signinForm.addEventListener('submit', signIn);
document.getElementById('signout-button').addEventListener('click', signOut);

initialize();
