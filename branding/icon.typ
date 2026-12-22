// Draws an SVG as a square icon. `size` is the number of pixels at 72 ppi.
#let size = int(sys.inputs.size) * 1pt
#set page(width: size, height: size, margin: 0pt, fill: none)
#image(sys.inputs.logo, width: size, height: size)
