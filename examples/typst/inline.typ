#import "@local/laymesh:0.13.1"
#let lay = laymesh.bind(file => read(file, encoding: none))
#set page(width: auto, height: auto, margin: 8mm)
#figure(lay("inline", body: ```lay
p = canvas(size=(85mm, 42mm), font_family="DejaVu Sans")
g = plot(size=(85mm, 42mm), x=axis(label="Time (s)"), y=axis(label="Signal"))
g.line(x=[0,1,2,3,4], y=[1,3,2,5,4], color="#0072B2", line_width=1.3pt)
p.add(g)
```), caption: [Inline LayMesh source.])
