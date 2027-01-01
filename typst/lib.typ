// Load through the caller so that paths resolve in the document, not in the package.
#let check = plugin("check.wasm")
#let crc(data) = str(check.checksum(data))
#let bind(load) = {
  let lay(id, body: none, width: auto, alt: none) = {
    let code = if body == none { none } else if type(body) == str { body } else { body.text }
    let external = code == none
    let path = if external and not id.ends-with(".lay") { "figs/" + id + ".lay" } else { id }
    let parts = path.split("/")
    let key = if external { parts.last().slice(0, -4) } else { id }
    assert(key.match(regex("^[a-zA-Z0-9_-]{1,70}$")) != none, message: "Invalid LayMesh figure ID")
    let dir = if parts.len() > 1 { parts.slice(0, -1).join("/") + "/" } else { "" }
    if sys.inputs.at("laymesh-discover", default: "0") == "1" {
      [#metadata((id: key, path: path, code: code, scoped: true)) <laymesh-request>]
      image(bytes("<svg xmlns='http://www.w3.org/2000/svg' width='85mm' height='42mm'/>"), format: "svg", width: width)
    } else {
      let stale(reason) = panic("LayMesh [" + id + "] " + reason + ". Run laymesh typst sync.")
      let pdf = load(dir + "lay_cache_" + key + ".pdf")
      let (name, mode, source-crc, fingerprint, ..files) = str(check.record(pdf)).split("|")
      if name != key or (mode == "external") != external { stale("mismatched PDF") }
      if crc(if external { load(path) } else { bytes(code) }) != source-crc { stale("source changed") }
      for entry in files {
        let (expected, name) = entry.split(":")
        let file = name.replace("%26", "&").replace("%3C", "<").replace("%3E", ">").replace("%7C", "|").replace("%3A", ":").replace("%25", "%")
        if crc(load(file)) != expected { stale("dependency changed: " + file) }
      }
      let svg-dir = sys.inputs.at("laymesh-svg", default: none)
      if svg-dir == none {
        image(pdf, format: "pdf", width: width, alt: alt)
      } else {
        image(load(svg-dir + "/" + dir + key + ".svg"), format: "svg", width: width, alt: alt)
      }
    }
  }
  lay
}
