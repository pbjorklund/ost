// What this run of OST has seen of each chat, shared by every view of it
// (the main window's conversation, pop-outs, side chats): a JavaScript
// module is loaded once per QML engine, so its state is the app's.
//
// When this run first loaded each chat's messages (chat id -> ms): Teams'
// "Show hidden chat history" row needs the chat to have been loaded before
// it was hidden (TASK-0706). desktop/tests/chat_session.test.mjs.

const loadedAt = new Map();

/** Note that `chatId`'s messages are loaded (the first time only). */
export function noteLoaded(chatId, now = Date.now()) {
    if (chatId && !loadedAt.has(chatId)) loadedAt.set(chatId, now);
}

/** When this run first loaded `chatId`'s messages, or Infinity if it hasn't. */
export function loadedAtOf(chatId) {
    return loadedAt.has(chatId) ? loadedAt.get(chatId) : Infinity;
}
