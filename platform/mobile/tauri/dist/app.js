'use strict'
// The page only shows what the Simple engine renders and sends events back.
const { invoke } = window.__TAURI__.core
const root = document.getElementById('root')
const toast = document.getElementById('toast')
const sheet = document.getElementById('sheet')
const $ = id => document.getElementById(id)

let toastTimer
function say(message) {
  toast.textContent = message
  toast.hidden = false
  clearTimeout(toastTimer)
  toastTimer = setTimeout(() => { toast.hidden = true }, 4000)
}

// Events run strictly one after another, so answers never cross.
let queue = Promise.resolve()
function run(task, view = show) {
  queue = queue.then(task).then(view).catch(e => say(String(e)))
  return queue
}
const send = (...fields) => { flush(); return run(() => invoke('office_event', { fields })) }

function show(reply) {
  if (!Array.isArray(reply) || reply.length === 0) return
  const [kind, body] = reply
  if (kind === 'render') render(body)
  else if (kind === 'status') { if ($('status')) $('status').textContent = body }
  else if (kind === 'error') say(body)
}

// A search changes the list only: replacing the field would lose keystrokes.
function search(text) {
  run(() => invoke('office_event', { fields: ['search', text] }), ([, html]) => {
    const next = document.createElement('template')
    next.innerHTML = html
    root.querySelector('.docs')?.replaceWith(next.content.querySelector('.docs'))
  })
}

function render(html) {
  const grid = root.querySelector('.grid')
  const at = grid && [grid.scrollLeft, grid.scrollTop]
  const docs = root.querySelector('.docs')
  const docsAt = docs && docs.scrollTop
  const focus = document.activeElement && document.activeElement.id
  const caret = focus === 'editor' && [$('editor').selectionStart, $('editor').selectionEnd]
  // The engine escapes every value it did not write itself.
  root.innerHTML = html
  if (at && root.querySelector('.grid')) root.querySelector('.grid').scrollTo(...at)
  if (docsAt && root.querySelector('.docs')) root.querySelector('.docs').scrollTop = docsAt
  const next = focus && $(focus)
  if (next) { next.focus({ preventScroll: true }); if (next.id === 'cell') next.select(); else if (next.id === 'search') next.setSelectionRange(next.value.length, next.value.length); else if (next.id === 'editor' && caret) next.setSelectionRange(...caret) }
  root.querySelector('.grid [aria-selected]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  followBack(!!root.querySelector('[data-screen=doc]'))
  offerUpdate()
}

// Updates. The engine decides whether to show anything; the store installs.
// These calls stay out of the event queue, so a slow store never delays typing.
const banner = $('update')
const update = action => invoke('office_update', { action })
let updateStep = 'notice'
function showBanner(message, ...buttons) {
  banner.querySelector('p').textContent = message
  banner.querySelector('div').replaceChildren(...buttons.map(([label, act, cls]) => {
    const b = document.createElement('button')
    b.textContent = label; b.className = cls ?? ''
    b.onclick = () => { banner.hidden = true; act() }
    return b
  }))
  banner.hidden = false
}
const askRestart = () => showBanner('The update is ready. Your documents are saved.',
  // Queued, so the last edit is stored before Play stops the app.
  ['Restart now', () => { flush(); keepCell(); run(() => update('restart')) }, 'primary'],
  ['Not now', () => {}])
async function getUpdate() {
  if (await update('start') === 'downloaded') askRestart()
}
// Once per start of the page, and only on the library, never over a document.
async function offerUpdate() {
  if (updateStep !== 'notice' || sheet.open || root.querySelector('[data-screen=doc]')) return
  updateStep = 'asked'
  try {
    const show = await update('notice')
    if (await update('check') === 'downloaded') askRestart()
    else if (show === 'show') {
      showBanner('A new version of Simple Office is available.',
        ['Update', () => getUpdate().catch(e => say(String(e))), 'primary'],
        ['Remind me later', () => update('later')], ['Skip this version', () => update('skip')])
    }
  } catch { /* An update question never disturbs the person's work. */ }
}

// Android: while a document is open, back closes the dialog, the preview or the
// document. On the library nothing listens, so the system leaves the app.
let back = null
async function followBack(open) {
  if (!/android/i.test(navigator.userAgent) || open === !!back) return
  if (!open) { const old = back; back = null; (await old).unregister(); return }
  back = window.__TAURI__.app.onBackButtonPress(() => { if (sheet.open) sheet.close(''); else { keepCell(); send('back') } })
}

// Typing: saved shortly after each pause and at once when the app is hidden.
let typed = null
let typeTimer
function flush() {
  if (typed === null) return
  const text = typed
  typed = null
  clearTimeout(typeTimer)
  run(() => invoke('office_event', { fields: ['text', text] }))
}
root.addEventListener('input', e => {
  if (e.target.id === 'editor') {
    typed = e.target.value
    clearTimeout(typeTimer)
    typeTimer = setTimeout(flush, 250)
  } else if (e.target.id === 'search' && !e.isComposing) search(e.target.value)
})
root.addEventListener('compositionend', e => { if (e.target.id === 'search') search(e.target.value) })
document.addEventListener('visibilitychange', () => { if (document.hidden) { flush(); keepCell() } })

// A half-entered cell is stored before anything else happens to the sheet.
function keepCell(moveTo = '') {
  const cell = $('cell')
  if (cell && (moveTo || cell.value !== cell.defaultValue)) send('set', cell.dataset.ref, cell.value, moveTo)
}
function below(ref) {
  const [, col, row] = /^([A-Z]+)(\d+)$/.exec(ref)
  return col + (Number(row) + 1)
}
root.addEventListener('keydown', e => {
  if (e.target.id === 'cell' && e.key === 'Enter' && !e.isComposing) { e.preventDefault(); keepCell(below(e.target.dataset.ref)) }
})

function replaceSelection(make) {
  const box = $('editor')
  const { selectionStart: from, selectionEnd: to, value } = box
  const [text, start, end] = make(value.slice(from, to), value, from, to)
  box.value = text
  box.focus()
  box.setSelectionRange(start, end)
  typed = text
  flush()
}
const mark = m => replaceSelection((picked, value, from, to) =>
  [value.slice(0, from) + m + picked + m + value.slice(to), from + m.length, to + m.length])
const line = prefix => replaceSelection((picked, value, from, to) => {
  const start = value.lastIndexOf('\n', from - 1) + 1
  const lines = value.slice(start, to).split('\n').map(l => prefix + l).join('\n')
  return [value.slice(0, start) + lines + value.slice(to), start + lines.length, start + lines.length]
})
const insert = what => replaceSelection((picked, value, from, to) =>
  [value.slice(0, from) + what + value.slice(to), from + what.length, from + what.length])

// One dialog for every question. Resolves to '' when dismissed.
function ask(title, text, buttons, value = null) {
  sheet.querySelector('h2').textContent = title
  sheet.querySelector('p').textContent = text
  sheet.querySelector('p').hidden = !text
  const input = sheet.querySelector('input')
  input.hidden = value === null
  input.value = value ?? ''
  input.setAttribute('aria-label', title)
  const menu = sheet.querySelector('menu')
  menu.replaceChildren(...[['', 'Cancel', ''], ...buttons].map(([v, label, cls]) => {
    const b = document.createElement('button')
    b.value = v; b.textContent = label; b.className = cls; b.type = v ? 'submit' : 'button'
    if (!v) b.onclick = () => sheet.close('')
    return b
  }))
  sheet.returnValue = ''
  sheet.showModal()
  return new Promise(done => sheet.addEventListener('close', () => done(sheet.returnValue && (value === null ? sheet.returnValue : input.value)), { once: true }))
}

const FORMATS = { docx: 'Word (DOCX)', md: 'Markdown', xlsx: 'Excel (XLSX)', csv: 'CSV' }
const host = {
  import: () => { flush(); run(() => invoke('office_import')) },
  delete: async name => { if (await ask('Delete document?', name + ' will be removed from this device.', [['yes', 'Delete', 'danger']])) send('delete', name) },
  rename: async name => { const next = await ask('Rename', '', [['yes', 'Rename', 'primary']], name); if (next) send('rename', next) },
  share: async list => {
    const format = await ask('Export', 'Choose a format, then a place to save.', list.split(',').map(f => [f, FORMATS[f], 'primary']))
    if (!format) return
    flush()
    run(async () => { if (await invoke('office_export', { format })) say('Exported') })
  },
  'cell-ok': () => keepCell(below($('cell').dataset.ref))
}

// Format buttons must not take the focus, or the keyboard would close.
root.addEventListener('pointerdown', e => { if (e.target.closest('.format button')) e.preventDefault() })
root.addEventListener('click', e => {
  const hit = e.target.closest('[data-ev],[data-host],[data-mark],[data-line],[data-insert]')
  if (!hit) return
  const d = hit.dataset
  if (d.mark) return mark(d.mark)
  if (d.line) return line(d.line)
  if (d.insert) return insert('\n| Item | Value |\n| --- | --- |\n| One | 1 |\n')
  if (d.host) { if (d.host !== 'cell-ok') keepCell(); return host[d.host](d.a) }
  keepCell()
  send(d.ev, d.a ?? '')
  if (d.ev === 'cell') run(() => $('cell')?.select())
})

// iOS lays its keyboard over the page: keep the app in the part still visible.
function fit() {
  root.style.height = visualViewport.height + 'px'
  scrollTo(0, 0)
  root.querySelector('.grid [aria-selected]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
}
visualViewport.addEventListener('resize', fit)
// Android's web view keeps the hidden pane out of its accessibility tree after
// a rotation shows it; drawing the screen again brings it back.
matchMedia('(min-width: 840px)').addEventListener('change', () => { keepCell(); send('start') })

send('start')
