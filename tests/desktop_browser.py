"""Exercise the delivered offline page with Playwright and system Chromium."""
from pathlib import Path
import sys
from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=sys.argv[1], args=["--no-sandbox"])
    page = browser.new_page()
    errors = []
    page.on("pageerror", lambda exc: errors.append(str(exc)))
    page.goto((Path(__file__).resolve().parents[1] / "Play" / "Free-Roam.html").as_uri())
    page.wait_for_function("document.querySelector('#status').textContent === 'On foot'")
    page.keyboard.press("e")
    assert page.evaluate("state.mode") == "walk"
    page.keyboard.down("w")
    page.wait_for_function("doorDistance(state)<1.7")
    page.keyboard.up("w")
    page.keyboard.press("e")
    assert page.evaluate("state.mode") == "drive"
    page.keyboard.down("w")
    page.keyboard.down("a")
    page.wait_for_function("state.car.yaw>.03")
    page.keyboard.up("a")
    page.keyboard.up("w")
    heading = page.evaluate("state.car.yaw")
    page.keyboard.down("ArrowRight")
    page.wait_for_function("state.look<-.1")
    page.keyboard.up("ArrowRight")
    assert page.evaluate("state.car.yaw") == heading
    page.keyboard.press("e")
    assert page.evaluate("state.mode") == "drive"
    page.keyboard.down("l")
    page.wait_for_function("state.lean>.08")
    page.keyboard.up("l")
    assert page.evaluate("state.car.yaw") == heading
    page.keyboard.press("r")
    assert page.evaluate("state.look") == 0
    page.keyboard.down("s")
    page.wait_for_function("state.car.speed < -1")
    page.keyboard.up("s")
    page.keyboard.down("Space")
    page.wait_for_function("state.car.speed===0")
    page.keyboard.up("Space")
    page.keyboard.press("e")
    assert page.evaluate("state.mode==='walk' && doorDistance(state)<1e-6 && state.walker.yaw===state.car.yaw")
    page.locator("#stereo").click()
    page.wait_for_function("stereo && document.querySelector('#stereo').ariaPressed==='true'")
    page.wait_for_timeout(100)
    assert page.evaluate("new Set(ctx.getImageData(0,0,canvas.width,canvas.height).data).size>12")
    page.locator("#reset").click()
    assert page.evaluate("state.mode==='walk' && state.car.z===0")
    assert not errors, errors
    browser.close()
