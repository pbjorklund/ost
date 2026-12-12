.pragma library
// Discover's request ids (feed pages, polls, preference changes), one
// counter for every Discover view: the main window's and its own window's
// both hear each answer, and a window closed and opened again must not
// reuse an id still in flight. A .pragma library is one instance per
// engine, so the count outlives any view.
var last = 0

function next() {
    last += 1
    return last
}
