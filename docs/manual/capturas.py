"""Capturas para el manual: corre el servidor de prueba (crowd-server), abre el operador y varios
teléfonos simulados en Chrome sin ventana, y guarda cada pantalla en docs/manual/img.

Uso (desde la carpeta del proyecto, con crowd-server corriendo):
    python docs/manual/capturas.py <puerto> <llave> [chrome]
"""
import asyncio, os, random, sys
from playwright.async_api import async_playwright

PORT, KEY = sys.argv[1], sys.argv[2]
CHROME = sys.argv[3] if len(sys.argv) > 3 else None
BASE = f"http://127.0.0.1:{PORT}"
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "img")
os.makedirs(OUT, exist_ok=True)
random.seed(7)


def ruta(n):
    return os.path.join(OUT, n + ".png")


def panel(page, titulo, tag="h2"):
    return page.locator("section.glass", has=page.locator(tag, has_text=titulo)).first


async def foto(loc, nombre):
    await loc.scroll_into_view_if_needed()
    await loc.screenshot(path=ruta(nombre))
    print("  ", nombre)


async def telefono(b, q):
    ctx = await b.new_context(viewport={"width": 390, "height": 760}, device_scale_factor=2, is_mobile=True, has_touch=True)
    p = await ctx.new_page()
    await p.goto(BASE + "/" + q)
    return p


async def main():
    async with async_playwright() as pw:
        kw = {"args": ["--use-fake-ui-for-media-stream", "--use-fake-device-for-media-stream"]}
        if CHROME:
            kw["executable_path"] = CHROME
        b = await pw.chromium.launch(**kw)
        op = await (await b.new_context(viewport={"width": 1440, "height": 900}, device_scale_factor=1.5)).new_page()
        await op.goto(f"{BASE}/operador/?k={KEY}")
        await op.wait_for_selector("#cueList .cue[data-i]")
        await op.evaluate("PCC.send({cmd:'newShow'})")
        await op.wait_for_timeout(800)
        # estado de licencia de ejemplo (el servidor de prueba no tiene licencia)
        lic = "{state:'trial',daysLeft:12,machineCode:'PX-7K2M-9QD4-H8TR-3WNA'}"
        await op.evaluate(f"PCCLic.onLic({lic})")

        # --- teléfonos ---
        unirse = await telefono(b, "")
        await unirse.wait_for_selector("#seatForm:not([hidden])")
        await unirse.select_option("#fSection", "centro")
        await unirse.select_option("#fRow", "F")
        await unirse.fill("#fSeat", "20")
        await unirse.screenshot(path=ruta("tel-unirse")); print("   tel-unirse")
        await unirse.click("#seatForm button[type=submit]")
        await unirse.wait_for_selector("#start:not([hidden])")
        await unirse.screenshot(path=ruta("tel-listo")); print("   tel-listo")
        zona = await telefono(b, "")
        await zona.wait_for_selector("#seatForm:not([hidden])")
        await zona.click("#useZone")
        await zona.wait_for_selector("#zoneForm:not([hidden])")
        await zona.screenshot(path=ruta("tel-zona")); print("   tel-zona")
        await zona.click("#zoneButtons button >> nth=0")
        phones = [unirse, zona]
        for _ in range(16):
            sec = random.choice(["izq", "centro", "der"])
            cols = 16 if sec == "centro" else 12
            phones.append(await telefono(b, f"?b={sec}:{random.randrange(14)}:{random.randrange(cols)}"))
        for p in phones:
            await p.wait_for_selector("#start:not([hidden])", timeout=8000)
            await p.click("#startBtn")
        await op.wait_for_timeout(1500)

        # --- Show en vivo ---
        await op.click("#goBtn"); await op.wait_for_timeout(400)
        await op.click("#goBtn"); await op.wait_for_timeout(400)
        await op.click("#goBtn"); await op.wait_for_timeout(2200)
        await op.screenshot(path=ruta("op-show")); print("   op-show")
        await foto(op.locator(".transport"), "show-transporte")
        await foto(op.locator("aside.glass", has=op.locator("h2", has_text="Salud de la red")), "show-salud")
        await foto(panel(op, "Vista previa del público"), "show-vista")
        await op.click("#v-show .seg button[data-m=heat]"); await op.wait_for_timeout(600)
        await foto(panel(op, "Vista previa del público"), "show-conexiones")
        await op.click("#v-show .seg button[data-m=live]")
        await op.click("#cueList .cue[data-i='2']"); await op.wait_for_timeout(300)
        await foto(panel(op, "Lista de cues"), "show-cues")
        await phones[3].screenshot(path=ruta("tel-ola")); print("   tel-ola")
        await foto(op.locator("nav#side"), "barra-lateral")

        # --- Licencia ---
        await op.click("#licChip"); await op.wait_for_timeout(300)
        await foto(op.locator("#licModal .glass"), "licencia")
        await op.click("#licCerrar")

        # --- Editor de efectos ---
        await op.click("nav#side a[data-view=efectos]"); await op.wait_for_timeout(300)
        await op.select_option("#eTarget", "2"); await op.wait_for_timeout(1200)
        await op.evaluate("window.scrollTo(0,0)")
        await op.screenshot(path=ruta("op-efectos")); print("   op-efectos")
        await foto(op.locator("#eLib").locator(".."), "efectos-biblioteca")
        await foto(op.locator("#eParams"), "efectos-parametros")
        await op.select_option("#eTarget", "-1")
        await op.click("#eLib button[data-k=text]")
        await op.fill("#pText", "HOLA MONTERREY"); await op.wait_for_timeout(1500)
        await foto(op.locator("#eParams"), "efectos-texto")
        await op.click("#ePreview"); await op.wait_for_timeout(2000)
        await phones[5].screenshot(path=ruta("tel-texto")); print("   tel-texto")
        await op.click("#eLib button[data-k=pulse]"); await op.wait_for_timeout(500)
        await foto(op.locator("#eParams"), "efectos-pulso")
        await op.click("#stopBtn") if await op.locator("#stopBtn").is_visible() else None

        # --- Mapa del venue ---
        await op.click("nav#side a[data-view=venue]"); await op.wait_for_timeout(1500)
        await op.evaluate("window.scrollTo(0,0)")
        await op.screenshot(path=ruta("op-venue")); print("   op-venue")
        cv = op.locator("#vCanvas")
        bb = await cv.bounding_box()
        await op.mouse.click(bb["x"] + bb["width"] * 0.5, bb["y"] + bb["height"] * 0.45)
        await op.wait_for_timeout(500)
        await foto(cv.locator(".."), "venue-seccion")
        await foto(panel(op, "Zonas"), "venue-zonas")
        await foto(panel(op, "Cómo se ubica cada teléfono"), "venue-modos")
        await foto(panel(op, "QR de acceso"), "venue-qr")
        await op.click("#calibBtn"); await op.wait_for_timeout(2500)
        await foto(op.locator(".modal:not([hidden]) .glass").first, "venue-calibracion")
        await op.click("#camClose")

        # --- Interacción y conexiones ---
        await op.click("nav#side a[data-view=conexiones]"); await op.wait_for_timeout(500)
        await op.click("#vStart"); await op.wait_for_timeout(1200)
        await phones[2].screenshot(path=ruta("tel-voto")); print("   tel-voto")
        for i, p in enumerate(phones):
            try:
                await p.click(f"#voteOptions button >> nth={[0, 1, 0, 2, 0][i % 5]}", timeout=2000)
            except Exception:
                pass
        await op.wait_for_timeout(1500)
        await foto(panel(op, "Votación en vivo"), "inter-votacion")
        await op.click("#vClose"); await op.wait_for_timeout(1500)
        await phones[2].screenshot(path=ruta("tel-voto-resultado")); print("   tel-voto-resultado")
        await op.click("#vClear"); await op.wait_for_timeout(500)

        await op.click("#gStart"); await op.wait_for_timeout(1000)
        await phones[4].screenshot(path=ruta("tel-juego")); print("   tel-juego")
        for _ in range(6):
            for p in phones[:10]:
                try:
                    await p.click("#cheerBtn", timeout=500)
                except Exception:
                    pass
        await op.wait_for_timeout(800)
        await foto(panel(op, "Juego: ¿qué zona hace más ruido?"), "inter-juego")
        await op.click("#gStop"); await op.wait_for_timeout(500); await op.click("#gClear")

        await op.click("#wStart"); await op.check("#wMsgs"); await op.wait_for_timeout(1200)
        z = phones[6]
        try:
            await z.click("#noteOpen", timeout=3000)
            await z.fill("#noteText", "¡Que vivan los novios! Muchas felicidades")
            await z.fill("#noteFrom", "Tía Lupita")
            await z.click("#noteSend")
        except Exception as e:
            print("   (mensaje boda)", e)
        await op.wait_for_timeout(1000)
        await z.screenshot(path=ruta("tel-boda")); print("   tel-boda")
        await foto(panel(op, "Modo boda"), "inter-boda")
        await op.click("#wStop"); await op.uncheck("#wMsgs")

        await foto(panel(op, "Entradas y salidas"), "inter-entradas")
        await foto(panel(op, "Fixture virtual para tu consola"), "inter-fixture")
        await foto(panel(op, "Seguridad"), "inter-seguridad")
        await op.evaluate("window.scrollTo(0,0)")
        await op.screenshot(path=ruta("op-conexiones")); print("   op-conexiones")
        await b.close()


asyncio.run(main())
