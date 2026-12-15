// Prueba de 15 días y licencia: aviso en la barra lateral y ventana para pegar la licencia.
// Quien decide es la app de escritorio (src-tauri/src/trial.rs); aquí solo se pinta su estado.
(function () {
  'use strict';
  const { S, send, $, esc } = PCC;
  let lic = null, abierta = false, esperando = false;

  const TEXTOS = {
    trial: ['Prueba de Pixel Crowd', 'Tienes 15 días para probar todo. Cuando tengas tu licencia, pégala aquí.'],
    limited: ['Terminó la prueba', 'Pixel Crowd sigue en modo demostración: hasta 10 teléfonos y sin guardar shows. Pide tu licencia con el código de equipo.'],
    expired: ['Terminó la prueba', 'Pide tu licencia con el código de equipo de abajo.'],
    tampered: ['La prueba de este equipo está bloqueada', 'Los archivos de control de la prueba se modificaron por fuera de la app. Escríbenos con este código y lo resolvemos.'],
    licensed: ['Licencia de Pixel Crowd', ''],
  };
  const bloquea = (l) => l && (l.state === 'tampered' || l.state === 'expired');

  function chip() {
    const c = $('#licChip');
    if (!c || !lic) return;
    c.hidden = false;
    let t, cls = '';
    if (lic.state === 'licensed') { t = 'Licencia · ' + (lic.licensee || ''); cls = lic.licenseNote ? 'warn' : 'ok'; }
    else if (lic.state === 'limited') { t = 'Modo demostración'; cls = 'warn'; }
    else if (bloquea(lic)) { t = 'Bloqueado · licencia'; cls = 'bad'; }
    else { t = lic.daysLeft === 1 ? 'Prueba · queda 1 día' : `Prueba · quedan ${lic.daysLeft} días`; cls = lic.daysLeft <= 2 || lic.clockBehind ? 'warn' : ''; }
    c.textContent = t;
    c.className = 'licchip ' + cls;
  }

  function pintar() {
    const m = $('#licModal');
    if (!m || !lic) return;
    const [titulo, cuerpo] = TEXTOS[lic.state] || TEXTOS.expired;
    $('#licTitulo').textContent = titulo;
    let extra = cuerpo;
    if (lic.state === 'licensed') extra = `A nombre de ${lic.licensee || '—'}. ${lic.until ? 'Vale hasta el ' + lic.until + '.' : 'Licencia permanente.'}`;
    if (lic.clockBehind) extra += ' La fecha de esta computadora está atrasada: corrígela (atrasarla no da más días).';
    if (lic.licenseNote) extra += ' ' + lic.licenseNote;
    $('#licCuerpo').textContent = extra;
    $('#licCodigo').textContent = lic.machineCode || '—';
    $('#licActivar').hidden = lic.state === 'licensed';
    $('#licPasar').hidden = !(lic.state === 'licensed' && lic.canTransfer);
    $('#licCerrar').hidden = bloquea(lic);
  }

  function abrir() {
    abierta = true;
    $('#licModal').hidden = false;
    $('#licMsg').textContent = '';
    pintar();
  }
  function cerrar() {
    if (bloquea(lic)) return;
    abierta = false;
    $('#licModal').hidden = true;
  }

  function construir() {
    const nav = $('nav#side .showbox');
    const c = document.createElement('button');
    c.id = 'licChip'; c.className = 'licchip'; c.hidden = true; c.type = 'button';
    c.onclick = abrir;
    nav.after(c);
    const m = document.createElement('div');
    m.className = 'modal'; m.id = 'licModal'; m.hidden = true;
    m.innerHTML = `<div class="glass" style="width:min(620px,100%)">
      <h2 id="licTitulo" style="font-size:20px"></h2>
      <p id="licCuerpo" class="dim" style="margin:0"></p>
      <div class="well" style="display:flex;align-items:center;gap:10px"><span class="dim small">Código de equipo</span><b class="mono grow" id="licCodigo" style="user-select:text;font-size:16px"></b><button id="licCopiar">Copiar</button></div>
      <div id="licActivar" style="display:flex;flex-direction:column;gap:8px">
        <label class="f">¿Ya tienes tu licencia? Pégala aquí<input id="licToken" placeholder="PX2.…" spellcheck="false" autocomplete="off"></label>
        <div style="display:flex;gap:8px"><button id="licBoton" class="primary">Activar</button></div>
      </div>
      <div id="licMsg" class="small"></div>
      <div style="display:flex;gap:8px;justify-content:flex-end"><button id="licPasar">Pasar a otro equipo</button><button id="licCerrar">Cerrar</button></div>
    </div>`;
    document.body.append(m);
    $('#licCerrar').onclick = cerrar;
    $('#licCopiar').onclick = async () => {
      try { await navigator.clipboard.writeText(lic.machineCode || ''); } catch (_) {
        const r = document.createRange(); r.selectNodeContents($('#licCodigo'));
        const s = getSelection(); s.removeAllRanges(); s.addRange(r);
      }
      $('#licCopiar').textContent = 'Copiado';
      setTimeout(() => ($('#licCopiar').textContent = 'Copiar'), 1500);
    };
    const activar = () => {
      const t = $('#licToken').value.trim();
      if (!t) { $('#licMsg').className = 'small bad'; $('#licMsg').textContent = 'Pega primero el código de la licencia.'; return; }
      esperando = true;
      $('#licBoton').disabled = true; $('#licBoton').textContent = 'Comprobando…';
      send({ cmd: 'lic.activar', token: t });
    };
    $('#licBoton').onclick = activar;
    $('#licToken').onkeydown = (e) => { if (e.key === 'Enter') activar(); };
    $('#licPasar').onclick = () => { if (confirm('¿Liberar la licencia de este equipo para usarla en otro? Aquí volverá a la prueba o al modo demostración.')) send({ cmd: 'lic.desactivar' }); };
  }

  function onLic(l) {
    if (!l || !l.state) return;
    const antes = lic && lic.state;
    lic = l;
    chip();
    if (bloquea(lic) && !abierta) abrir();
    else if (abierta) pintar();
    if (antes && antes !== 'licensed' && lic.state === 'licensed' && abierta) { $('#licMsg').className = 'small ok'; $('#licMsg').textContent = 'Licencia activada. ¡Gracias!'; }
  }

  function onRespuesta(m) {
    esperando = false;
    $('#licBoton').disabled = false; $('#licBoton').textContent = 'Activar';
    $('#licMsg').className = 'small ' + (m.ok ? 'ok' : 'bad');
    $('#licMsg').textContent = m.ok ? (m.desactivada ? 'Licencia liberada. Ya la puedes activar en otro equipo.' : 'Licencia activada. ¡Gracias!') : (m.error || 'No se pudo activar.');
    if (m.ok) $('#licToken').value = '';
  }

  window.PCCLic = { construir, onLic, onRespuesta };
})();
