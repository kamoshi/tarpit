(() => {
  const $ = (id) => document.getElementById(id); let source;
  function connect() {
    if (source) source.close(); $('status').textContent = '● CONNECTING'; $('status').className = 'status'; $('stream').textContent = 'Secure channel established.\n\nBEGIN TRANSMISSION //\n\n'; $('links').textContent = 'Index pending…';
    const token = window.location.pathname.startsWith('/data-export/') ? window.location.pathname.split('/').pop() : crypto.randomUUID();
    source = new EventSource('/api/data_stream/' + token);
    source.addEventListener('start', e => { const m = JSON.parse(e.data); $('archive-id').textContent=m.archive_id; $('record-count').textContent=m.record_count; $('current-time').textContent=m.current_time; $('status').textContent='● STREAMING'; });
    source.addEventListener('word', e => { const t=JSON.parse(e.data).text; const out=$('stream'); out.textContent += (out.textContent.endsWith('\n')?'':' ') + t; out.scrollTop=out.scrollHeight; });
    source.addEventListener('newline', () => { $('stream').textContent += '\n\n'; });
    source.addEventListener('progress', e => { const p=JSON.parse(e.data); $('progress').textContent=`${p.words_sent}/${p.words_total} words (${p.percent}%)`; });
    source.addEventListener('links', e => { $('links').textContent=''; JSON.parse(e.data).forEach(l => { const row=document.createElement('a'); row.className='link'; row.href=l.href; [l.timestamp, l.filename, `(${l.size})`].forEach(v=>{const s=document.createElement('span');s.textContent=v;row.append(s)}); $('links').append(row); }); });
    source.addEventListener('done', () => { $('status').textContent='● COMPLETE'; source.close(); }); source.onerror=()=>{ if(source.readyState===EventSource.CLOSED){$('status').textContent='● DISCONNECTED';} };
  }
  $('reconnect').addEventListener('click', connect); connect();
})();
