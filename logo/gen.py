# Gera a logo do Minevates (SVG). Paleta e motivo de terminal inspirados no dati.dev.br.
F = {  # fonte pixel 5x7
 'M':["10001","11011","10101","10101","10001","10001","10001"],
 'I':["11111","00100","00100","00100","00100","00100","11111"],
 'N':["10001","11001","10101","10101","10011","10001","10001"],
 'E':["11111","10000","10000","11110","10000","10000","11111"],
 'V':["10001","10001","10001","10001","01010","01010","00100"],
 'A':["01110","10001","10001","11111","10001","10001","10001"],
 'T':["11111","00100","00100","00100","00100","00100","00100"],
 'S':["01111","10000","10000","01110","00001","00001","11110"],
}
NAVY, TEAL, WHITE = "#05070F", "#3CE8C9", "#EEF3FF"

def word(text, x, y, px, fill):
    out = []
    for ch in text:
        for r, row in enumerate(F[ch]):
            for c, bit in enumerate(row):
                if bit == "1":
                    out.append(f'<rect x="{x+c*px}" y="{y+r*px}" width="{px}" height="{px}"/>')
        x += 6 * px
    return f'<g fill="{fill}">{"".join(out)}</g>', x

def cube(cx, cy, s):
    w, h = 0.866 * s, s / 2
    top = f"{cx},{cy-s} {cx+w},{cy-h} {cx},{cy} {cx-w},{cy-h}"
    left = f"{cx-w},{cy-h} {cx},{cy} {cx},{cy+s} {cx-w},{cy+h}"
    right = f"{cx+w},{cy-h} {cx},{cy} {cx},{cy+s} {cx+w},{cy+h}"
    # prompt ">_" na face esquerda, em coordenadas unitárias projetadas na face
    prompt = (f'<g transform="matrix({w},{h},0,{s},{cx-w},{cy-h})" fill="none" stroke="{NAVY}" '
              f'stroke-width="0.1" stroke-linecap="square" stroke-linejoin="miter">'
              f'<polyline points="0.2,0.28 0.46,0.5 0.2,0.72"/><line x1="0.56" y1="0.72" x2="0.82" y2="0.72"/></g>')
    # "pixels" na face direita
    dots = (f'<g transform="matrix({w},{-h},0,{s},{cx},{cy})" fill="{TEAL}">'
            f'<rect x="0.18" y="0.2" width="0.2" height="0.2"/><rect x="0.58" y="0.44" width="0.2" height="0.2" opacity=".6"/>'
            f'<rect x="0.3" y="0.64" width="0.2" height="0.2" opacity=".35"/></g>')
    return (f'<polygon points="{top}" fill="{WHITE}"/><polygon points="{left}" fill="{TEAL}"/>'
            f'<polygon points="{right}" fill="#12705F"/>{prompt}{dots}')

def svg(w, h, body, bg=True):
    back = f'<rect width="{w}" height="{h}" fill="{NAVY}"/>' if bg else ""
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" shape-rendering="crispEdges">{back}{body}</svg>'

px = 14
a, x = word("MINE", 300, 101, px, WHITE)
b, x = word("VATES", x, 101, px, TEAL)
full = cube(160, 150, 100) + a + b
open("minevates-logo.svg", "w").write(svg(x + 40, 300, full))
open("minevates-logo-transparente.svg", "w").write(svg(x + 40, 300, full, bg=False))
open("minevates-icone.svg", "w").write(svg(256, 256, cube(128, 128, 104)))
