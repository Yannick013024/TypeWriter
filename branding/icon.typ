// Draws the logo as a square icon. `size` is the number of pixels at 72 ppi and
// `margin` the empty part on each side.
#let size = int(sys.inputs.size) * 1pt
#let margin = eval(sys.inputs.margin) * size
#set page(width: size, height: size, margin: margin, fill: none)
#image("logo.svg", width: 100%, height: 100%)
