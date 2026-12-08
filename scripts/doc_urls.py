"""Publish and verify fragment-preserving redirects for released documentation."""

import html
import json
import posixpath
import re
from functools import lru_cache
from urllib.parse import unquote

from site_support import ROOT

OUT = ROOT / "site/dist"
DATA = re.compile(
    r'<script type="application/json" id="redirect-data">(.*?)</script>', re.S
)


def published_urls():
    return json.loads((ROOT / "site/published-urls.json").read_text())["urls"]


def routes():
    table = json.loads((ROOT / "site/redirects.json").read_text())
    for stem, rule in table.items():
        if stem.endswith(".html"):
            yield stem, "en" if stem.startswith("en/") else "zh-CN", rule
        else:
            yield stem + ".zh-CN.html", "zh-CN", rule
            yield "en/" + stem + ".html", "en", rule


def write_redirects(pages):
    for output, lang, rule in routes():
        path = OUT / output
        if path.exists():
            raise ValueError(f"Redirect would shadow a real page: {output}")

        def destination(target):
            if "href" in target:
                dest = target["href"]
            else:
                dest = pages[target["to"], lang]["output"]
            link = posixpath.relpath(dest, posixpath.dirname(output))
            return link + ("#" + target["fragment"] if target.get("fragment") else "")

        default = destination(rule)
        mapping = {
            key: destination(
                value
                if isinstance(value, dict)
                else {"to": rule["to"], "fragment": value}
            )
            for key, value in rule.get("fragments", {}).items()
        }
        data = json.dumps(
            {"default": default, "fragments": mapping}, ensure_ascii=False
        ).replace("<", "\\u003c")
        href = html.escape(default, quote=True)
        label = "Open the current guide" if lang == "en" else "打开新版文档"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(
            f'''<!doctype html><html lang="{lang}"><meta charset="utf-8">
<link rel="canonical" href="{href}"><title>{label} · LayMesh</title>
<script type="application/json" id="redirect-data">{data}</script>
<script>
const route = JSON.parse(document.getElementById("redirect-data").textContent);
let fragment = location.hash.slice(1);
try {{ fragment = decodeURIComponent(fragment); }} catch {{}}
const target = Object.hasOwn(route.fragments, fragment) ? route.fragments[fragment] :
  (location.hash ? route.default.split("#")[0] + location.hash : route.default);
location.replace(target);
</script>
<meta http-equiv="refresh" content="0;url={href}">
<a href="{href}">{label}</a></html>''',
            encoding="utf-8",
        )


@lru_cache(maxsize=None)
def destinations(path):
    content = path.read_text(encoding="utf-8")
    match = DATA.search(content)
    return (
        set(re.findall(r'\bid="([^"]+)"', content)),
        json.loads(match[1]) if match else None,
    )


def verify_url(url):
    filename, _, fragment = url.partition("#")
    seen = set()
    while True:
        if filename in seen:
            raise ValueError(f"{url}: redirect cycle through {filename}")
        seen.add(filename)
        path = OUT / filename
        if not path.is_file():
            raise ValueError(f"{url}: missing {filename}")
        ids, route = destinations(path)
        if not route:
            if fragment and unquote(fragment) not in ids:
                raise ValueError(f"{url}: no #{fragment} in {filename}")
            return
        target = route["fragments"].get(unquote(fragment))
        if target is None:
            target = (
                route["default"].split("#")[0] + "#" + fragment
                if fragment
                else route["default"]
            )
        dest, _, fragment = target.partition("#")
        filename = posixpath.normpath(posixpath.join(posixpath.dirname(filename), dest))


def check_urls():
    urls = set(published_urls())
    for output, _, rule in routes():
        if not (OUT / output).is_file() or not destinations(OUT / output)[1]:
            raise ValueError(f"Missing redirect page: {output}")
        urls.add(output)
        urls.update(output + "#" + key for key in rule.get("fragments", {}))
    for url in sorted(urls):
        verify_url(url)
    print(
        f"Verified {len(published_urls())} frozen URLs and all configured redirect targets"
    )
