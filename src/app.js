const $ = id => document.getElementById(id);
const labels = { legendary: '典藏', epic: '史诗', rare: '稀有', normal: '精选' };
const icons = { crown: '♛', crystal: '◆', gift: '▣', coin: '◈', star: '✦', feather: '❧' };
let state, draft, busy = false, sound = true, audio;
const escapeHtml = v => String(v).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);
const icon = p => `<div class="prize-icon ${p.rarity}">${p.image ? `<img src="${escapeHtml(p.image)}" alt="${escapeHtml(p.name)}">` : icons[p.icon] || '✧'}</div>`;
function toast(message) { $('toast').textContent = message; $('toast').style.display = 'block'; clearTimeout(toast.timer); toast.timer = setTimeout(() => $('toast').style.display = 'none', 4000); }
function tone(frequency = 520, delay = 0) {
  if (!sound) return;
  try {
    audio ||= new AudioContext();
    const osc = audio.createOscillator(), gain = audio.createGain();
    osc.type = 'sine'; osc.frequency.value = frequency;
    osc.connect(gain); gain.connect(audio.destination);
    const start = audio.currentTime + delay;
    gain.gain.setValueAtTime(0, start); gain.gain.linearRampToValueAtTime(.065, start + .02); gain.gain.exponentialRampToValueAtTime(.001, start + .65);
    osc.start(start); osc.stop(start + .7);
  } catch { /* 音频不可用时不影响抽奖。 */ }
}
function render() {
  $('title').textContent = state.title; document.title = state.title;
  $('draw-total').textContent = (state.sessionDraws ?? 0).toLocaleString();
  $('pool-count').textContent = String(state.prizes.length).padStart(2, '0');
  $('prize-list').innerHTML = state.prizes.map(p => `<div class="prize-row ${p.rarity}">${icon(p)}<div><strong>${escapeHtml(p.name)}</strong></div></div>`).join('');
  const notice = poolNotice();
  $('pool-notice').hidden = !notice;
  $('pool-notice-text').textContent = notice;
}
function poolNotice() {
  if (!state.prizes.length) return '奖池为空，请先添加奖品后再抽奖。';
  if (!state.prizes.some(p => (p.weight > 0 || p.scheduledDraws?.some(n => n > state.sessionDraws)) && p.stock !== 0)) return '当前没有可抽奖品，请添加奖品、补充库存或启用中奖权重。';
  return '';
}
function lock(value) {
  busy = value;
  for (const id of ['draw-one', 'draw-five', 'admin-open', 'history-open']) $(id).disabled = value;
}
async function startDraw(count) {
  if (busy) return;
  const notice = poolNotice();
  if (notice) {
    $('pool-alert-text').textContent = notice;
    $('pool-alert').showModal();
    return;
  }
  lock(true);
  try {
    const response = await window.lottery.draw(count);
    state = response.state;
    document.body.classList.add('drawing');
    $('stage-text').textContent = '星光流转 · 幸运即将揭晓';
    tone(260); tone(390, .25); tone(520, .5);
    await new Promise(resolve => setTimeout(resolve, 2600));
    document.body.classList.remove('drawing');
    render();
    $('result-cards').innerHTML = response.results.map((p, i) => `<article class="reward-card ${p.rarity}" style="animation-delay:${i * .28}s">${icon(p)}<strong>${escapeHtml(p.name)}</strong><small>× 1</small></article>`).join('');
    $('result-dialog').showModal();
    $('result-confirm').disabled = true;
    await new Promise(resolve => setTimeout(resolve, (count - 1) * 280 + 650));
    tone(660); tone(880, .12); tone(1100, .24);
    $('result-confirm').disabled = false; $('result-confirm').focus();
  } catch (e) { toast(e.message.replace(/^Error invoking remote method '[^']+': Error: /, '')); lock(false); }
  finally { document.body.classList.remove('drawing'); $('stage-text').textContent = '心之所向 · 皆有回响'; }
}
$('pool-toggle').onclick = () => {
  const visible = $('pool-panel').hidden;
  $('pool-panel').hidden = !visible;
  $('pool-toggle').setAttribute('aria-checked', String(visible));
  $('main-stage').classList.toggle('pool-hidden', !visible);
};
$('draw-one').onclick = () => startDraw(1);
$('draw-five').onclick = () => startDraw(5);
$('result-confirm').onclick = () => { $('result-dialog').close(); lock(false); $('draw-one').focus(); };
$('result-dialog').addEventListener('cancel', e => e.preventDefault());
$('sound').onclick = () => { sound = !sound; $('sound').textContent = '音效：' + (sound ? '开' : '关'); };
document.querySelectorAll('[data-close]').forEach(b => b.onclick = () => $(b.dataset.close).close());
function renderAdmin() {
  $('admin-rows').innerHTML = draft.map((p, i) => `<div class="admin-row" data-index="${i}"><label class="image-upload">${icon(p)}<small>更换图片</small><input type="file" accept="image/png,image/jpeg,image/webp" data-image="${i}"></label><div><label>奖品名称<input data-field="name" value="${escapeHtml(p.name)}" required maxlength="30"></label><label>奖品描述<input data-field="detail" value="${escapeHtml(p.detail)}" maxlength="80"></label></div><label>品质<select data-field="rarity">${Object.entries(labels).map(([v, t]) => `<option value="${v}" ${v === p.rarity ? 'selected' : ''}>${t}</option>`).join('')}</select></label><label>中奖权重<input type="number" data-field="weight" value="${p.weight}" min="0" max="100000" step="1" required></label><label>剩余库存<input type="number" data-field="stock" value="${p.stock}" min="-1" max="1000000" step="1" required></label><label>指定中奖次数<input data-field="scheduledDraws" value="${escapeHtml((p.scheduledDraws || []).join(','))}" placeholder="如 2,5,10"></label><label>重置库存<input type="number" data-field="resetStock" value="${p.resetStock ?? p.stock}" min="-1" max="1000000" step="1" required></label><button type="button" class="quiet remove-image" data-remove-image="${i}">移除图片</button><button type="button" class="delete" data-delete="${i}" aria-label="删除${escapeHtml(p.name)}">×</button></div>`).join('');
  if (!draft.length) $('admin-rows').innerHTML = '<div class="empty">奖池为空，请点击下方「添加奖品」。</div>';
}
function openAdmin() { draft = structuredClone(state.prizes); $('activity-title').value = state.title; $('admin-error').textContent = ''; renderAdmin(); $('admin-dialog').showModal(); }
$('admin-open').onclick = openAdmin;
$('pool-add').onclick = openAdmin;
$('pool-alert-add').onclick = () => { $('pool-alert').close(); openAdmin(); };
$('import-pool').onclick = () => $('pool-file').click();
$('pool-file').onchange = async e => {
  const file = e.target.files[0]; e.target.value = '';
  if (!file) return;
  const currentDraft = draft;
  $('admin-error').textContent = '';
  try {
    if (file.size > 100 * 1024 * 1024) throw Error('奖池文件不能超过 100 MB');
    let data;
    try { data = JSON.parse((await file.text()).replace(/^\uFEFF/, '')); }
    catch { throw Error('无法读取 JSON，请选择正确的奖池设置文件'); }
    const config = await window.lottery.importPool(data);
    if (draft !== currentDraft || !$('admin-dialog').open) return;
    draft = config.prizes; $('activity-title').value = config.title; renderAdmin();
    $('admin-error').textContent = `已导入 ${draft.length} 个奖品，请检查后点击「保存设置」替换当前奖池。抽奖记录不受影响。`;
    $('admin-dialog').scrollTop = 0;
  } catch (error) {
    if (draft === currentDraft && $('admin-dialog').open) $('admin-error').textContent = error.message.replace(/^Error invoking remote method '[^']+': Error: /, '');
  }
};
$('export-pool').onclick = async () => {
  try {
    if (await window.lottery.exportPool({ title: $('activity-title').value, prizes: draft })) toast('奖池已导出，包含当前编辑的奖品、图片、权重和库存');
  } catch (error) { $('admin-error').textContent = error.message.replace(/^Error invoking remote method '[^']+': Error: /, ''); }
};
$('admin-rows').addEventListener('input', e => {
  if (!e.target.dataset.field) return;
  const field = e.target.dataset.field, i = Number(e.target.closest('.admin-row').dataset.index);
  draft[i][field] = field === 'scheduledDraws' ? e.target.value.split(/[,，;；\s]+/).filter(Boolean).map(Number) : ['weight', 'stock', 'resetStock'].includes(field) ? Number(e.target.value) : e.target.value;
});
$('admin-rows').addEventListener('change', async e => {
  if (e.target.dataset.image === undefined) return;
  const file = e.target.files[0]; if (!file) return;
  if (file.size > 2 * 1024 * 1024 || !['image/png', 'image/jpeg', 'image/webp'].includes(file.type)) { $('admin-error').textContent = '请选择小于 2 MB 的 PNG、JPG 或 WebP 图片'; return; }
  const prize = draft[Number(e.target.dataset.image)];
  const currentDraft = draft;
  try {
    const bitmap = await createImageBitmap(file);
    const scale = Math.min(1, 512 / Math.max(bitmap.width, bitmap.height));
    const canvas = document.createElement('canvas');
    canvas.width = Math.max(1, Math.round(bitmap.width * scale)); canvas.height = Math.max(1, Math.round(bitmap.height * scale));
    canvas.getContext('2d').drawImage(bitmap, 0, 0, canvas.width, canvas.height); bitmap.close();
    if (draft !== currentDraft || !draft.includes(prize) || !$('admin-dialog').open) return;
    prize.image = canvas.toDataURL('image/png'); renderAdmin();
  } catch { $('admin-error').textContent = '图片读取失败，请选择有效图片'; }
});
$('admin-rows').addEventListener('click', e => {
  if (e.target.dataset.removeImage !== undefined) { draft[Number(e.target.dataset.removeImage)].image = ''; renderAdmin(); return; }
  if (e.target.dataset.delete === undefined) return;
  draft.splice(Number(e.target.dataset.delete), 1); renderAdmin();
});
$('add-prize').onclick = () => {
  if (draft.length >= 30) { $('admin-error').textContent = '最多设置 30 个奖品'; return; }
  draft.push({ id: crypto.randomUUID(), name: '新奖品', detail: '', rarity: 'rare', weight: 10, stock: -1, resetStock: -1, scheduledDraws: [], image: '', icon: 'gift' }); renderAdmin(); $('admin-rows').lastElementChild.scrollIntoView({ block: 'nearest' });
};
$('admin-form').onsubmit = async e => {
  e.preventDefault();
  try { state = await window.lottery.save({ title: $('activity-title').value, prizes: draft }); render(); $('admin-dialog').close(); toast('奖品设置已保存'); }
  catch (e) { $('admin-error').textContent = e.message.replace(/^Error invoking remote method '[^']+': Error: /, ''); }
};
function renderHistory() {
  $('history-count').textContent = `已保存 ${state.history.length} 条记录（最多保留最近 10,000 条），展示最近 200 条`;
  $('history-list').innerHTML = state.history.length ? state.history.slice(0, 200).map(p => `<div class="history-item ${p.rarity}">${icon(p)}<strong>${escapeHtml(p.name)}</strong><time>${escapeHtml(new Date(p.time).toLocaleString('zh-CN'))}</time><button class="quiet danger" data-record="${escapeHtml(p.recordId)}" aria-label="删除${escapeHtml(p.name)}的抽奖记录">删除</button></div>`).join('') : '<div class="empty">暂无抽奖记录，开启你的下一份幸运吧。</div>';
  $('clear-history').disabled = !state.history.length;
  $('export').disabled = !state.history.length;
}
$('history-open').onclick = () => {
  renderHistory();
  $('history-dialog').showModal();
};
let pendingHistoryAction = null, deleting = false;
function confirmHistoryDelete(recordId) {
  pendingHistoryAction = recordId;
  $('delete-message').textContent = recordId === null ? `确定清空全部 ${state.history.length} 条抽奖记录？此操作无法撤销。` : '确定删除这条抽奖记录？此操作无法撤销。';
  $('delete-error').textContent = '';
  $('delete-dialog').showModal();
}
$('history-list').onclick = e => {
  const button = e.target.closest('[data-record]');
  if (button) confirmHistoryDelete(button.dataset.record);
};
$('clear-history').onclick = () => confirmHistoryDelete(null);
$('delete-dialog').addEventListener('cancel', e => { if (deleting) e.preventDefault(); });
$('delete-confirm').onclick = async () => {
  if (deleting) return;
  deleting = true; $('delete-confirm').disabled = true; $('delete-cancel').disabled = true;
  try {
    state = pendingHistoryAction === null ? await window.lottery.clearHistory() : await window.lottery.deleteRecord(pendingHistoryAction);
    render(); renderHistory(); $('delete-dialog').close(); toast(pendingHistoryAction === null ? '抽奖记录已清空' : '抽奖记录已删除');
  } catch { $('delete-error').textContent = '删除失败，请重试'; }
  finally { deleting = false; $('delete-confirm').disabled = false; $('delete-cancel').disabled = false; }
};
$('export').onclick = async () => { try { if (await window.lottery.export()) toast('抽奖记录已导出'); } catch { toast('导出失败，请检查文件是否被占用'); } };
for (let i = 0; i < 32; i++) { const star = document.createElement('i'); star.style.cssText = `left:${10 + Math.random() * 80}%;top:${8 + Math.random() * 80}%;animation-delay:${Math.random() * 4}s`; $('sparkles').append(star); }
window.lottery.state().then(data => { state = data; render(); }).catch(() => { lock(true); toast('数据加载失败，请重新启动应用'); });

let resetting = false;
$('reset-open').onclick = () => { $('reset-error').textContent = ''; $('reset-dialog').showModal(); };
$('reset-dialog').addEventListener('cancel', e => { if (resetting) e.preventDefault(); });
$('reset-confirm').onclick = async () => {
  if (resetting) return;
  resetting = true; $('reset-confirm').disabled = true; $('reset-cancel').disabled = true;
  try {
    state = await window.lottery.reset(); draft = structuredClone(state.prizes);
    $('activity-title').value = state.title; renderAdmin(); render();
    $('reset-dialog').close(); toast('已恢复库存，本次抽奖次数已归零');
  } catch (e) { $('reset-error').textContent = e.message; }
  finally { resetting = false; $('reset-confirm').disabled = false; $('reset-cancel').disabled = false; }
};
