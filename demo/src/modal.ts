import { getCurrentWindow } from '@tauri-apps/api/window';
import { emit } from '@tauri-apps/api/event';

const status = document.getElementById('status');

// Send message to main window
document.getElementById('sendMessage')?.addEventListener('click', async () => {
    try {
        await emit('modal-message', { text: 'Hello from modal!', timestamp: Date.now() });
        if (status) status.textContent = '✅ Message sent to main window';
        console.log('📤 Emitted modal-message event');
    } catch (e) {
        console.error('Failed to send message:', e);
        if (status) status.textContent = '❌ Failed to send message';
    }
});

// Test console log
document.getElementById('testBtn')?.addEventListener('click', () => {
    console.log('🧪 Test log from modal dialog');
    console.warn('⚠️ Test warning from modal');
    console.error('❌ Test error from modal');
    if (status) status.textContent = '📝 Console messages logged';
});

// Close modal
document.getElementById('closeBtn')?.addEventListener('click', async () => {
    try {
        const window = getCurrentWindow();
        await window.close();
    } catch (e) {
        console.error('Failed to close window:', e);
    }
});

// Listen for messages from main window
window.addEventListener('DOMContentLoaded', () => {
    console.log('🎨 Modal dialog initialized');
});
