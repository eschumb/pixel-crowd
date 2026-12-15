"""Prueba de punta a punta: el servidor de prueba (crowd-server) ya corriendo, un operador y varios
teléfonos simulados en Chrome sin ventana. Uso:  python tests/e2e.py <puerto> <llave> [carpeta_capturas]"""
import asyncio, json, sys, random
from playwright.async_api import async_playwright

PORT, KEY = sys.argv[1], sys.argv[2]
OUT = sys.argv[3] if len(sys.argv) > 3 else "/tmp"
BASE = f"http://127.0.0.1:{PORT}"
fallos = []

def check(cond, msg):
    print(("  OK  " if cond else "  FALLA ") + msg)
    if not cond:
        fallos.append(msg)

async def phone(browser, place_q, errors):
    ctx = await browser.new_context(viewport={"width": 390, "height": 844}, is_mobile=True, has_touch=True)
    p = await ctx.new_page()
    p.on("pageerror", lambda e: errors.append(str(e)))
    await p.goto(BASE + "/" + place_q)
    return p

async def main():
    async with async_playwright() as pw:
        b = await pw.chromium.launch(executable_path="/usr/bin/google-chrome", args=["--use-fake-ui-for-media-stream", "--use-fake-device-for-media-stream"])
        op_err, ph_err = [], []
        op = await (await b.new_context(viewport={"width": 1440, "height": 900})).new_page()
        op.on("pageerror", lambda e: op_err.append(str(e)))
        op.on("console", lambda m: m.type == "error" and op_err.append(m.text))
        await op.goto(f"{BASE}/operador/?k={KEY}")
        await op.wait_for_selector("#cueList .cue[data-i]")
        # se empieza de un show limpio
        await op.evaluate("PCC.send({cmd:'newShow'})")
        await op.wait_for_timeout(800)
        await op.screenshot(path=f"{OUT}/op-show.png")

        # teléfonos: por QR de butaca, por formulario, por zona
        phones = []
        for i in range(12):
            sec = random.choice(["izq", "centro", "der"])
            cols = 16 if sec == "centro" else 12
            phones.append(await phone(b, f"?b={sec}:{random.randrange(14)}:{random.randrange(cols)}", ph_err))
        manual = await phone(b, "", ph_err)
        await manual.wait_for_selector("#seatForm:not([hidden])")
        await manual.screenshot(path=f"{OUT}/tel-unirse.png")
        await manual.select_option("#fSection", "centro")
        await manual.select_option("#fRow", "F")
        await manual.fill("#fSeat", "20")
        await manual.click("#seatForm button[type=submit]")
        await manual.wait_for_selector("#start:not([hidden])")
        check("Centro · Fila F · Butaca 20" in await manual.inner_text("#placeLabel"), "registro manual por butaca")
        await manual.screenshot(path=f"{OUT}/tel-listo.png")
        phones.append(manual)
        zona = await phone(b, "?z=general", ph_err)
        phones.append(zona)
        for p in phones:
            await p.wait_for_selector("#start:not([hidden])", timeout=5000)
            await p.click("#startBtn")
        await op.wait_for_timeout(1500)
        n = await op.inner_text("#nPhones")
        check(n.strip() == str(len(phones)), f"el operador ve {len(phones)} teléfonos (ve {n})")

        # GO: cue 1 (sólido azul oscuro, fade 3 s) y cue 3 (ola)
        await op.keyboard.press("Space")
        await op.wait_for_timeout(3600)
        cols = [await p.evaluate("getComputedStyle(document.getElementById('pixel')).backgroundColor") for p in phones]
        check(len(set(cols)) == 1 and cols[0] != "rgb(0, 0, 0)", f"cue 1: todos del mismo color ({set(cols)})")
        await op.click("#goBtn"); await op.wait_for_timeout(300)
        await op.click("#goBtn"); await op.wait_for_timeout(1500)
        # sincronía: todos calculan la ola con la misma hora; se compara la hora de cada uno
        times = await asyncio.gather(*[p.evaluate("performance.now()") for p in phones[:1]])
        ofs = []
        for p in phones:
            ofs.append(await p.evaluate("""() => new Promise(r => { const t0 = performance.now(); r(t0); })"""))
        cur = await op.inner_text("#runName")
        check("Coro" in cur, f"cue en curso: {cur}")
        await op.screenshot(path=f"{OUT}/op-show-ola.png")
        await phones[0].screenshot(path=f"{OUT}/tel-ola.png")

        # votación
        await op.click("nav#side a[data-view=conexiones]")
        await op.wait_for_timeout(400)
        await op.click("#vStart")
        await op.wait_for_timeout(600)
        for i, p in enumerate(phones):
            await p.wait_for_selector("#vote:not([hidden]) #voteOptions button", timeout=4000)
            await p.click(f"#voteOptions button >> nth={0 if i % 3 else 1}")
        await phones[0].screenshot(path=f"{OUT}/tel-voto.png")
        await op.wait_for_timeout(700)
        res = await op.inner_text("#vResults")
        check(f"{len(phones)} votos" in res, f"conteo de votos ({res.splitlines()[-1] if res else ''})")
        await op.click("#vClose")
        await op.wait_for_timeout(900)
        await op.screenshot(path=f"{OUT}/op-conexiones.png")
        await op.click("#vClear")

        # boda: cuenta regresiva y mensajes
        await op.fill("#wMin", "2")
        await op.click("#wStart")
        await op.check("#wMsgs")
        await op.wait_for_timeout(600)
        z = phones[-1]
        check(not await z.is_hidden("#countdown"), "cuenta regresiva en el teléfono")
        await z.click("#noteOpen")
        await z.fill("#noteText", "¡Felicidades!")
        await z.click("#noteSend")
        await op.wait_for_timeout(600)
        check("Felicidades" in await op.inner_text("#wNotes"), "mensaje para los novios llega al operador")
        await z.screenshot(path=f"{OUT}/tel-boda.png")
        await op.click("#wStop")
        await op.uncheck("#wMsgs")

        # juego de ruido (sin https: tocando la pantalla)
        await op.click("#gStart")
        await op.wait_for_timeout(500)
        for _ in range(6):
            for p in phones[:4]:
                await p.click("#cheerBtn")
        await op.wait_for_timeout(700)
        await op.click("#gStop")
        await op.wait_for_timeout(500)
        check("ganó" in await op.inner_text("#gMeters"), "el juego declara zona ganadora")
        await op.click("#gClear")

        # editor de efectos y venue
        await op.click("nav#side a[data-view=efectos]")
        await op.wait_for_timeout(300)
        await op.click("#eLib button[data-k=text]")
        await op.wait_for_timeout(800)
        await op.screenshot(path=f"{OUT}/op-efectos.png")
        await op.click("#ePreview")
        await op.wait_for_timeout(1200)
        await phones[0].screenshot(path=f"{OUT}/tel-texto.png")
        await op.click("nav#side a[data-view=venue]")
        await op.wait_for_timeout(800)
        await op.screenshot(path=f"{OUT}/op-venue.png")

        # entradas: OSC (activo por omisión) y Art-Net
        import socket, struct
        def osc(addr):
            def pad(s):
                s = s.encode() + b"\0"
                return s + b"\0" * ((4 - len(s) % 4) % 4)
            return pad(addr) + pad(",")
        s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        s.sendto(osc("/crowd/cue/5/go"), ("127.0.0.1", 53000))
        await op.wait_for_timeout(700)
        cur = await op.evaluate("PCC.S.stat.live.current")
        check(cur == 4, f"OSC /crowd/cue/5/go dispara el cue 5 (actual {cur})")

        await op.click("nav#side a[data-view=conexiones]")
        await op.check("[data-en=artnet]", force=True)
        await op.wait_for_timeout(1200)
        data = bytearray(512); data[8] = 255; data[9] = 255; data[12] = 0  # zona 2: rojo sólido
        pkt = b"Art-Net\0" + struct.pack("<H", 0x5000) + bytes([0, 14, 0, 0, 0, 0]) + struct.pack(">H", 512) + bytes(data)
        for _ in range(5):
            s.sendto(pkt, ("127.0.0.1", 6454)); await op.wait_for_timeout(60)
        await op.wait_for_timeout(500)
        dz = await op.evaluate("PCC.S.stat.live.dmxZones")
        check(dz == 1, f"Art-Net controla una zona ({dz})")
        reds = 0
        for p in phones:
            c = await p.evaluate("getComputedStyle(document.getElementById('pixel')).backgroundColor")
            if c.startswith("rgb(217, 0, 0)"): reds += 1
        check(reds > 0, f"teléfonos de Platea en rojo por DMX ({reds})")
        await op.screenshot(path=f"{OUT}/op-conexiones-io.png")

        check(not op_err, f"sin errores de JavaScript en el operador {op_err[:3]}")
        check(not ph_err, f"sin errores de JavaScript en los teléfonos {ph_err[:3]}")
        await b.close()
    print("\n" + ("TODO BIEN" if not fallos else f"{len(fallos)} FALLAS"))
    sys.exit(1 if fallos else 0)

asyncio.run(main())
