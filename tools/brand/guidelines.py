"""Builds the brand guidelines and the design tokens.

Usage: python3 tools/brand/guidelines.py fr|en OUTPUT_DIR, then print the HTML file to PDF with a
Chromium browser (--print-to-pdf, --no-pdf-header-footer, --allow-file-access-from-files).
"""
import math, sys, json, base64, pathlib
ROOT = pathlib.Path(__file__).resolve().parents[2]
HERE = pathlib.Path(__file__).parent
FR = sys.argv[1] == 'fr'
t = lambda fr, en: fr if FR else en
uri = lambda p: 'file://' + str(p)

H13 = [44, 80, 58, 90, 66, 46, 86, 94, 60, 82, 96, 64, 44]
CC = ['#ff8a1f', '#ffb300', '#86c22f', '#22c55e', '#10c4b0', '#12aee0', '#1f7bff', '#4a4dff', '#7a2bff', '#b026e0', '#ec2d9c', '#ff2e6e', '#ff5240']
W, R0, KR, OP = 38, 146, 104, 62
INK, EDGE = '#17171b', '#4b4b54'
A = lambda i, n=13, op=OP: -45 + op / 2 + i * (360 - op) / (n - 1)
pt = lambda a, r, c=256: (c + r * math.cos(math.radians(a)), c + r * math.sin(math.radians(a)))


def bar(a, r0, r1, w, col, extra=''):
    (x0, y0), (x1, y1) = pt(a, r0), pt(a, r1)
    return f'<path d="M{x0:.2f} {y0:.2f}L{x1:.2f} {y1:.2f}" stroke="{col}" stroke-width="{w}" stroke-linecap="round" fill="none" {extra}/>'


def mark(k=1.0, cols=CC, ink=INK, edge=EDGE, pointer='#fff', rot=0, count=13):
    """The mark; k grows the bars, rot turns the pointer, count hides the last bars."""
    b = ''.join(bar(A(i), R0, R0 + max(1, h * k), W, cols[i]) for i, h in enumerate(H13) if i < count)
    e = f'stroke="{edge}" stroke-width="8"' if edge else ''
    return b + f'<circle cx="256" cy="256" r="{KR}" fill="{ink}" {e}/>' + bar(-45 + rot, 36, 76, 36, pointer)


KNOB, DELAY, STEP, GROW = 1.05, .14, .04, .58


def arrive(x):
    """cubic-bezier(0.16, 1, 0.3, 1) at the moment x, from 0 to 1."""
    x = min(1, max(0, x))
    low, high = 0.0, 1.0
    for _ in range(40):
        u = (low + high) / 2
        low, high = (u, high) if 3 * u * (1 - u) ** 2 * .16 + 3 * u * u * (1 - u) * .3 + u ** 3 < x else (low, u)
    return 3 * u * (1 - u) ** 2 + 3 * u * u * (1 - u) + u ** 3 if 0 < x < 1 else x


def opening(ms):
    """The animated mark as it is after ms milliseconds."""
    b = ''
    for i, h in enumerate(H13):
        x = (ms / 1000 - DELAY - i * STEP) / GROW
        if x > 0:
            b += bar(A(i), R0, R0 + max(1, h * arrive(x)), W, CC[i])
    return b + mark(rot=-270 * (1 - arrive(ms / 1000 / KNOB)), count=0)


def svg(body, size='', box='0 0 512 512', style=''):
    s = f'width="{size}"' if size else ''
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{box}" {s} style="display:block;{style}">{body}</svg>'


read = lambda n: (ROOT / 'assets/logo' / n).read_text()
horiz = lambda tone: read(f'openstentor-horizontal-{tone}-background.svg')
stack = lambda tone: read(f'openstentor-stacked-{tone}-background.svg')
small = read('openstentor-mark-small.svg')
one = read('openstentor-mark-one-colour.svg')


def lum(h):
    v = [int(h[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    v = [c / 12.92 if c <= .03928 else ((c + .055) / 1.055) ** 2.4 for c in v]
    return .2126 * v[0] + .7152 * v[1] + .0722 * v[2]


def contrast(a, b):
    x, y = sorted((lum(a), lum(b)), reverse=True)
    return (x + .05) / (y + .05)


NEUTRALS = [(t('Encre', 'Ink'), INK), (t('Graphite', 'Graphite'), '#6e6e73'), (t('Brume', 'Mist'), '#f5f5f7'), (t('Papier', 'Paper'), '#ffffff')]
SOUND = [(t('Violet', 'Violet'), '#7a2bff'), (t('Bleu', 'Blue'), '#1f7bff'), (t('Turquoise', 'Teal'), '#10c4b0'), (t('Vert', 'Green'), '#22c55e'), (t('Soleil', 'Sun'), '#ffb300'), (t('Corail', 'Coral'), '#ff5240'), (t('Framboise', 'Raspberry'), '#ec2d9c')]
ACTION = '#7a2bff'
rgb = lambda h: ', '.join(str(int(h[i:i + 2], 16)) for i in (1, 3, 5))


def level_line(w, h, n, col=None, seed=3):
    out = ''
    for i in range(n):
        v = .18 + .8 * abs(math.sin(i * .61 + seed) * math.cos(i * .23 + seed * .7))
        x = (i + .5) * w / n
        c = col or CC[int(i / n * 13)]
        bw = w / n * .52
        out += f'<path d="M{x:.1f} {h / 2 - v * (h - bw) / 2:.1f}V{h / 2 + v * (h - bw) / 2:.1f}" stroke="{c}" stroke-width="{bw:.1f}" stroke-linecap="round"/>'
    return f'<svg viewBox="0 0 {w} {h}" style="display:block;width:100%">{out}</svg>'


def pad(x, y, s, f, r=.28):
    k, e = s * r, .78
    return (f'<path d="M{x + k} {y}H{x + s - k}C{x + s - k * (1 - e)} {y} {x + s} {y + k * (1 - e)} {x + s} {y + k}V{y + s - k}C{x + s} {y + s - k * (1 - e)} {x + s - k * (1 - e)} {y + s} {x + s - k} {y + s}'
            f'H{x + k}C{x + k * (1 - e)} {y + s} {x} {y + s - k * (1 - e)} {x} {y + s - k}V{y + k}C{x} {y + k * (1 - e)} {x + k * (1 - e)} {y} {x + k} {y}Z" fill="{f}"/>')


pages = []


def page(body, name='', cls='', style=''):
    n = len(pages) + 1
    foot = f'<footer><span>{name}</span><span>{n}</span></footer>' if name else ''
    pages.append(f'<section class="{cls}" style="{style}">{body}{foot}</section>')


# 1 cover
page(f'''<div style="position:absolute;right:-430px;top:-330px;width:1300px">{svg(mark())}</div>
<div style="position:absolute;left:96px;bottom:104px"><h1 style="font-size:126px">OpenStentor</h1><p class="lead" style="margin-top:14px">{t("Charte graphique", "Brand guidelines")}</p></div>''')

# 2 idea
page(f'''<div class="two"><div><h1>{t("Un potard<br>et son son.", "A knob<br>and its sound.")}</h1>
<p class="lead" style="max-width:620px">{t("OpenStentor met une console entière entre les mains de tout le monde. Le logo montre ce geste : on tourne un bouton, et le son répond.", "OpenStentor puts a whole console in everyone's hands. The logo shows that gesture: turn a knob, and the sound answers.")}</p></div>
<div style="position:relative;width:640px;margin:auto">{svg(mark(), style="overflow:visible")}
<p class="note" style="left:480px;top:20px;width:260px"><b>{t("L'ouverture", "The opening")}</b><br>{t("Le cercle n'est jamais fermé. Le code non plus.", "The circle never closes. Neither does the code.")}</p>
<p class="note" style="left:-150px;top:470px;width:210px"><b>{t("Treize barres", "Thirteen bars")}</b><br>{t("Un son vivant, dans les couleurs des pads.", "A living sound, in the colours of the pads.")}</p>
<p class="note" style="left:500px;top:500px;width:230px"><b>{t("Le potard", "The knob")}</b><br>{t("La main sur la console.", "A hand on the console.")}</p></div></div>''', t("L'idée", "The idea"))

# 3 name
voices = ''
for i in range(50):
    v = .16 + .84 * math.sin(math.pi * (i + .5) / 50) ** 1.5 * (.62 + .38 * abs(math.sin(i * 1.9 + .6)))
    x, c = 16 + i * 28.16, CC[int(i / 50 * 13)]
    voices += f'<path d="M{x:.1f} {150 - v * 136:.1f}V{150 + v * 136:.1f}" stroke="{c}" stroke-width="14" stroke-linecap="round"/>'
page(f'''<h1 style="font-size:108px">{t("Une voix de stentor", "A stentorian voice")}</h1>
<p class="lead" style="max-width:1130px;margin-top:22px">{t("Dans l'Iliade, Stentor est le héraut des Grecs. Sa voix est aussi forte que celle de cinquante hommes réunis. Cinquante barres, une seule voix.", "In the Iliad, Stentor is the herald of the Greeks. His voice is as loud as that of fifty men together. Fifty bars, one voice.")}</p>
<div style="position:absolute;left:96px;right:96px;top:330px">{svg(voices, box="0 0 1412 300", style="width:100%")}</div>
<div style="position:absolute;left:96px;right:96px;bottom:92px;display:grid;grid-template-columns:repeat(4,1fr);gap:44px">
<div><h3>Open</h3><p>{t("Ouvert : le code est libre, gratuit, et chacun peut y prendre part.", "The code is free, open to read, and anyone can take part.")}</p></div>
<div><h3>Stentor</h3><p>{t("Donner de la voix et la porter loin. C'est tout le travail d'une console, et le nôtre est de la rendre facile.", "To give voice, and carry it far. That is the whole work of a console, and ours is to make it easy.")}</p></div>
<div><h3>{t("À l'écrit", "In writing")}</h3><p>{t("OpenStentor, en un mot, avec deux capitales. Jamais « Open Stentor », « OPENSTENTOR » ni « OS ».", "OpenStentor, one word, two capitals. Never “Open Stentor”, “OPENSTENTOR” or “OS”.")}</p></div>
<div><h3>{t("À l'oral", "Out loud")}</h3><p>{t("« Openne stan-tor » en français, « open sten-tor » en anglais. Quatre syllabes, la dernière porte.", "“Open sten-tor” in English, “openne stan-tor” in French. Four syllables.")}</p></div></div>''', t("Le nom", "The name"))

# 4 motto
page(f'''<h1 style="font-size:104px;color:#fff;margin:16px 0 0 -4px;white-space:nowrap">{t("Haut, fort et libre comme l'air", "Loud, clear and free as the air")}</h1>
<div style="position:absolute;left:96px;right:96px;top:282px">{svg(voices, box="0 0 1412 300", style="width:100%")}</div>
<div style="position:absolute;left:96px;right:96px;bottom:84px;display:grid;grid-template-columns:1fr 1fr 1fr;gap:60px;color:#c9c9cf">
<div><h3 style="color:#fff">{t("La devise", "The motto")}</h3><p>{t("« Haut et fort » pour Stentor, « libre » pour Open. Et l'air, parce que c'est lui qui porte la voix.", "“Loud and clear” for Stentor, “free” for Open. And the air, because it carries the voice.")}</p></div>
<div><h3 style="color:#fff">{t("Le signe", "The sign")}</h3><p>{t("La Voix : cinquante barres pour cinquante hommes. Toujours entière, toujours dans cet ordre, jamais étirée.", "The Voice: fifty bars for fifty men. Always whole, always in this order, never stretched.")}</p></div>
<div><h3 style="color:#fff">{t("Ensemble", "Together")}</h3><p>{t("Ils signent une affiche, une vidéo, une page. Une fois par support, et jamais à la place du logo.", "They sign a poster, a video, a page. Once each, and never in place of the logo.")}</p></div></div>''', style="background:" + INK)

# 3 logo
page(f'''<div class="center"><div style="width:1080px">{horiz("light")}</div></div>
<p class="cap" style="left:96px;bottom:96px;width:640px">{t("La version horizontale est la première à utiliser. L'insigne et le nom voyagent ensemble tant qu'il y a la place.", "The horizontal version comes first. The mark and the name travel together whenever there is room.")}</p>''', t("Le logo", "The logo"))

# 4 other versions
page(f'''<h2>{t("Trois formats, un seul signe", "Three formats, one sign")}</h2>
<div style="display:grid;grid-template-columns:1.5fr 1fr 1fr;gap:72px;align-items:end;margin-top:120px">
<div><div style="width:560px">{horiz("light")}</div><h3>{t("Horizontal", "Horizontal")}</h3><p>{t("Site, documents, en-têtes, génériques.", "Website, documents, headers, credits.")}</p></div>
<div><div style="width:300px">{stack("light")}</div><h3>{t("Vertical", "Stacked")}</h3><p>{t("Affiches, autocollants, formats carrés.", "Posters, stickers, square formats.")}</p></div>
<div><div style="width:230px">{svg(mark())}</div><h3>{t("Insigne seul", "Mark alone")}</h3><p>{t("Icône de l'application, avatar, favicon.", "Application icon, avatar, favicon.")}</p></div></div>''', t("Le logo", "The logo"))

# 5 construction
g = ''
for r in (KR, R0 - W / 2, R0 + 96 + W / 2):
    g += f'<circle cx="256" cy="256" r="{r}" fill="none" stroke="{ACTION}" stroke-width="1"/>'
for i in range(13):
    x, y = pt(A(i), 290)
    g += f'<path d="M256 256L{x:.1f} {y:.1f}" stroke="{ACTION}" stroke-width=".6" stroke-dasharray="3 4"/>'
for s in (-1, 1):
    x, y = pt(-45 + s * OP / 2, 300)
    g += f'<path d="M256 256L{x:.1f} {y:.1f}" stroke="{ACTION}" stroke-width="1.4"/>'
ghost = mark(cols=['#d9d9df'] * 13, ink='#c9c9d1', edge='')
page(f'''<div class="two"><div style="width:760px;margin:auto">{svg(ghost + g, box="-50 -50 612 612")}</div>
<div><h2>{t("Construction", "Construction")}</h2><dl>
<dt>{t("Le potard", "The knob")}</dt><dd>{t("Un cercle, 41 % de la largeur du signe.", "One circle, 41% of the width of the sign.")}</dd>
<dt>{t("Les barres", "The bars")}</dt><dd>{t("Treize, réparties tous les 24,8°. Bouts ronds. Leur longueur varie du simple au double.", "Thirteen, every 24.8°. Round ends. The longest is twice the shortest.")}</dd>
<dt>{t("L'ouverture", "The opening")}</dt><dd>{t("62°, centrée sur l'axe du repère, à 45° en haut à droite. C'est l'angle de la marque.", "62°, centred on the pointer, at 45° to the upper right. This is the angle of the brand.")}</dd>
<dt>{t("Petites tailles", "Small sizes")}</dt><dd>{t("Sous 40 pixels, un dessin à part : neuf barres plus épaisses.", "Under 40 pixels, its own drawing: nine thicker bars.")}</dd></dl></div></div>''', t("Le logo", "The logo"))

# 6 space and sizes
m = 104
page(f'''<h2>{t("De l'air autour, une taille minimale", "Room to breathe, a smallest size")}</h2>
<div class="two" style="height:500px;align-items:center"><div style="position:relative;display:inline-block;padding:92px;background:repeating-linear-gradient(45deg,#efeaff 0 8px,#fff 8px 16px)"><div style="background:#fff;width:620px">{horiz("light")}</div></div>
<div style="display:flex;gap:38px;align-items:end">
<div>{svg(small.split(">", 1)[1].rsplit("</svg>", 1)[0], 16)}<p style="white-space:nowrap">16 px</p></div><div>{svg(small.split(">", 1)[1].rsplit("</svg>", 1)[0], 32)}<p style="white-space:nowrap">32 px</p></div><div>{svg(mark(), 48)}<p style="white-space:nowrap">48 px</p></div><div>{svg(mark(), 96)}<p style="white-space:nowrap">96 px</p></div><div>{svg(mark(), 180)}<p style="white-space:nowrap">180 px</p></div></div></div>
<div class="two" style="margin-top:20px;height:auto;align-items:start"><p>{t("L'espace libre autour du logo vaut au moins un rayon de potard, de chaque côté.", "The free space around the logo is at least one knob radius on every side.")}</p>
<p>{t("Logo horizontal : 120 px ou 30 mm de large au minimum. Insigne : 16 px ou 5 mm.", "Horizontal logo: at least 120 px or 30 mm wide. Mark: 16 px or 5 mm.")}</p></div>''', t("Le logo", "The logo"))

# 7 backgrounds
mono_w = one.replace('#111111', '#ffffff').replace('#111', '#fff')
mono_w = mono_w.replace('stroke="#fff" stroke-width="36"', f'stroke="{ACTION}" stroke-width="36"')
page(f'''<div style="position:absolute;inset:0;display:grid;grid-template-columns:repeat(4,1fr)">
<div class="half" style="background:#fff">{horiz("light")}<p>{t("Papier", "Paper")}</p></div>
<div class="half" style="background:#f5f5f7">{horiz("light")}<p>{t("Brume", "Mist")}</p></div>
<div class="half" style="background:{INK};color:#fff">{horiz("dark")}<p>{t("Encre", "Ink")}</p></div>
<div class="half" style="background:{ACTION};color:#fff"><div style="width:190px;margin:auto">{mono_w}</div><p>{t("Sur une couleur vive : une seule teinte", "On a strong colour: one tint only")}</p></div></div>''')

# 8 don'ts
bad = [
    (t("Changer les couleurs", "Change the colours"), svg(mark(cols=['#b9a06a'] * 13, ink='#6b5a2e', edge=''), 190)),
    (t("Le pencher", "Tilt it"), f'<div style="transform:rotate(28deg);width:190px">{svg(mark())}</div>'),
    (t("L'étirer", "Stretch it"), f'<div style="transform:scale(1.35,.72);width:170px">{svg(mark())}</div>'),
    (t("Lui ajouter une ombre", "Add a shadow"), f'<div style="filter:drop-shadow(10px 16px 10px #0007);width:180px">{svg(mark())}</div>'),
    (t("Fermer le cercle", "Close the circle"), svg(mark() + bar(-58, R0, R0 + 70, W, '#ff5240') + bar(-32, R0, R0 + 60, W, '#ff8a1f'), 190)),
    (t("Le poser sur un fond chargé", "Put it on a busy ground"), f'<div style="background:repeating-linear-gradient(60deg,#22c55e 0 12px,#ffb300 12px 24px,#1f7bff 24px 36px);padding:22px;width:200px">{svg(mark())}</div>'),
]
page(f'''<h2>{t("Ce qu'on ne lui fait pas", "What we never do to it")}</h2><div style="display:grid;grid-template-columns:repeat(3,1fr);gap:26px 60px;margin-top:34px">''' +
     ''.join(f'<div style="display:flex;align-items:center;gap:34px;height:278px"><div style="width:250px;display:grid;place-items:center">{d}</div><p style="max-width:190px">{n}</p></div>' for n, d in bad) + '</div>', t("Le logo", "The logo"))

# 9 colours
cols = ''.join(f'<div style="flex:1;background:{h};color:{"#fff" if contrast(h, "#ffffff") >= 3.4 else INK};padding:30px 24px;display:flex;flex-direction:column;justify-content:flex-end"><b>{n}</b><span>{h.upper()}</span><span>{rgb(h)}</span></div>' for n, h in SOUND)
neu = ''.join(f'<div style="flex:{f};background:{h};color:{"#fff" if lum(h) < .4 else INK};padding:30px 24px;display:flex;flex-direction:column;justify-content:flex-end;{"border-right:1px solid #e3e3e8" if h == "#ffffff" else ""}"><b>{n}</b><span>{h.upper()}</span><span>{rgb(h)}</span></div>' for (n, h), f in zip([NEUTRALS[3], NEUTRALS[2], NEUTRALS[0], NEUTRALS[1]], (4, 3, 2, 1)))
page(f'''<div style="position:absolute;inset:0;display:flex;flex-direction:column"><div style="flex:1.15;display:flex;position:relative">{neu}<h2 style="position:absolute;left:96px;top:72px">{t("Le calme d'abord", "Calm comes first")}</h2></div><div style="flex:1;display:flex">{cols}</div></div>''')

# 10 colour use
rows = ''
for n, h in [(t('Encre', 'Ink'), INK), (t('Graphite', 'Graphite'), '#6e6e73')] + SOUND:
    cw, cm, ci = contrast(h, '#ffffff'), contrast(h, '#f5f5f7'), contrast(h, INK)
    use = lambda v: t('texte', 'text') if v >= 4.5 else (t('grand titre', 'large title') if v >= 3 else t('forme seulement', 'shape only'))
    f = lambda v: f'{v:.1f}'.replace('.', ',') if FR else f'{v:.1f}'
    rows += f'<tr><td><i style="background:{h}"></i>{n}</td><td>{h.upper()}</td><td>{f(cw)}<em>{use(cw)}</em></td><td>{f(ci) if h != INK else "–"}<em>{use(ci) if h != INK else ""}</em></td></tr>'
page(f'''<div class="two" style="grid-template-columns:560px 1fr;align-items:start"><div><h2>{t("La couleur est du son", "Colour is sound")}</h2>
<p class="lead">{t("Blanc, gris clair et encre occupent neuf dixièmes de la surface. La couleur arrive quand quelque chose sonne, s'allume ou se touche.", "White, light grey and ink fill nine tenths of the surface. Colour arrives when something sounds, lights up or is touched.")}</p>
<p>{t("Le violet est réservé au bouton principal et aux liens. Dans l'application, la couleur appartient aux canaux et aux pads : aucun réglage n'y porte la couleur de la marque.", "Violet is for the main button and links only. In the application, colour belongs to channels and pads: no control wears the colour of the brand.")}</p>
<p>{t("Jamais de doré ni de beige, de dégradé décoratif, de pastel délavé sur fond sombre.", "Never gold or beige, decorative gradients, or washed-out pastels on dark.")}</p></div>
<table><tr><th></th><th></th><th>{t("Sur papier", "On paper")}</th><th>{t("Sur encre", "On ink")}</th></tr>{rows}</table></div>''', t("Les couleurs", "Colours"))

# 11 type
page(f'''<div style="position:absolute;left:84px;top:40px;font-size:470px;font-weight:700;letter-spacing:-.04em;line-height:1">Écho</div>
<div style="position:absolute;left:96px;bottom:104px;right:96px;display:grid;grid-template-columns:1fr 1fr 1fr;gap:60px;align-items:end">
<div><h3>Radio Canada</h3><p>{t("Dessinée pour les écrans d'une radio publique. Libre, ouverte, à l'aise avec tous les accents.", "Drawn for the screens of a public broadcaster. Free, open, at ease with every accent.")}</p></div>
<div style="font-size:30px;line-height:1.35">ABCDEFGHIJKLM<br>abcdefghijklmnopq<br>àâçéèêëîïôœùûü</div>
<div style="font-size:64px;font-weight:700;font-variant-numeric:tabular-nums;letter-spacing:-.02em;line-height:1.05">00:15:03<br>−12,5 dB</div></div>''', t("La typographie", "Typography"))

# 12 hierarchy
page(f'''<div style="text-align:center;padding-top:26px"><p style="font-size:30px;font-weight:700;margin:0">{t("Soixante-quatre pads", "Sixty-four pads")}</p>
<h1 style="font-size:124px;margin:10px 0 26px">{t("Appuyez. Ça joue.", "Press. It plays.")}</h1>
<p class="lead" style="max-width:860px;margin:0 auto;text-align:center">{t("Déposez huit sons d'un coup, coupez-les, donnez-leur une couleur. La console les garde, même quand l'ordinateur est éteint.", "Drop eight sounds at once, trim them, give them a colour. The console keeps them, even with the computer off.")}</p>
<span class="btn" style="margin-top:34px">{t("Télécharger", "Download")}</span></div>
<div style="position:absolute;left:96px;right:96px;bottom:104px;display:grid;grid-template-columns:repeat(4,1fr);gap:40px">
<div><h3>{t("Titre", "Headline")}</h3><p>{t("Gras, 56 à 124 px, approche −2,5 %, interligne 1,02. Huit mots au plus.", "Bold, 56 to 124 px, tracking −2.5%, leading 1.02. Eight words at most.")}</p></div>
<div><h3>{t("Surtitre", "Line above")}</h3><p>{t("Gras, un quart du titre. Il nomme le sujet, en minuscules.", "Bold, a quarter of the headline. It names the subject, in lower case.")}</p></div>
<div><h3>{t("Chapeau", "Lead")}</h3><p>{t("Régulier, 24 px, graphite, 60 signes par ligne.", "Regular, 24 px, graphite, 60 characters a line.")}</p></div>
<div><h3>{t("Texte et valeurs", "Text and values")}</h3><p>{t("Régulier, 16 à 18 px. Chiffres de même largeur, unité après une espace.", "Regular, 16 to 18 px. Figures of equal width, unit after a space.")}</p></div></div>''', t("La typographie", "Typography"))

# 13 shapes
pads = ''.join(pad(i % 4 * 116, i // 4 * 116, 100, SOUND[i % 7][1] if i < 7 else INK) for i in range(8))
page(f'''<h2>{t("Quatre formes, toutes venues de la console", "Four shapes, all from the console")}</h2>
<div style="display:grid;grid-template-columns:repeat(4,1fr);gap:64px;margin-top:76px;align-items:end">
<div><div class="shape">{svg(mark(), 250)}</div><h3>{t("L'anneau", "The ring")}</h3><p>{t("La signature. Immense et coupé par le bord, ou tout petit et entier.", "The signature. Huge and cropped by the edge, or tiny and whole.")}</p></div>
<div><div class="shape" style="align-items:center">{level_line(300, 170, 15)}</div><h3>{t("La ligne de niveau", "The level line")}</h3><p>{t("L'anneau déroulé. Sépare, rythme, montre qu'un son passe.", "The ring unrolled. It separates, gives rhythm, shows that sound is passing.")}</p></div>
<div><div class="shape">{svg(pads, 300, "0 0 448 216")}</div><h3>{t("Le pad", "The pad")}</h3><p>{t("Un carré aux angles continus, rayon 28 %. Pour ce qui se touche.", "A square with continuous corners, 28% radius. For what can be touched.")}</p></div>
<div><div class="shape">{svg(f'<path d="M0 250H300M0 250L212 38" stroke="{INK}" stroke-width="3" fill="none"/><path d="M70 250A70 70 0 0 0 49.5 200.5" stroke="{ACTION}" stroke-width="6" fill="none"/>' + bar(0, 0, 0, 0, INK).replace("M", "M", 1) + f'<path d="M150 100L212 38" stroke="{ACTION}" stroke-width="22" stroke-linecap="round"/>', 260, "-12 4 330 260")}</div><h3>45°</h3><p>{t("L'angle du repère. Les regards, les entrées et les cadrages montent vers la droite.", "The angle of the pointer. Looks, entrances and framings rise to the right.")}</p></div></div>''', t("Les formes", "Shapes"))

# 14 imagery
shot = uri(HERE / 'console.png')
page(f'''<div style="position:absolute;inset:0;background:#f5f5f7"></div>
<div style="position:absolute;left:600px;top:96px;width:1290px;border-radius:70px;overflow:hidden"><img src="{shot}" style="display:block;width:100%"></div>
<div style="position:absolute;left:96px;top:72px;width:440px"><h2>{t("La console, rien d'autre", "The console, nothing else")}</h2></div>
<p class="cap" style="left:96px;bottom:96px;width:420px">{t("Vue de dessus ou au ras des touches, immense, coupée par le bord, sur un fond uni. Une seule lumière douce. Pas de bureau décoré, pas de personnages, pas de logo du fabricant. Partout où l’image paraît, une ligne dit : RØDECaster Pro II, conçue et fabriquée par RØDE.", "From above or level with the keys, huge, cropped by the edge, on a plain ground. One soft light. No styled desk, no people, no maker’s logo. Wherever the picture appears, one line says: RØDECaster Pro II, designed and made by RØDE.")}</p>''', t("Les images", "Images"))

# 15 motion
moments = (0, 180, 280, 420, 600, 1200)
page(f'''<h2>{t("On tourne, ça s'allume", "Turn it, it lights up")}</h2>
<div style="display:grid;grid-template-columns:repeat(6,1fr);gap:26px;margin-top:100px">''' + ''.join(f'<div>{svg(opening(ms))}<p style="text-align:center">{ms} ms</p></div>' for ms in moments) +
     f'''</div><div style="position:absolute;left:96px;right:96px;bottom:104px;display:grid;grid-template-columns:repeat(3,1fr);gap:60px">
<div><h3>{t("Un geste, une réponse", "One gesture, one answer")}</h3><p>{t("Un seul mouvement à la fois. Il part de ce qu'on touche ou de la position dans la page.", "One movement at a time. It starts from what is touched, or from the place in the page.")}</p></div>
<div><h3>{t("Le rythme", "The pace")}</h3><p>{t("120 ms pour une touche, 400 ms pour un panneau, 1,2 s pour le logo. Départ franc, arrivée longue et douce.", "120 ms for a key, 400 ms for a panel, 1.2 s for the logo. A frank start, a long soft arrival.")}</p></div>
<div><h3>{t("Jamais", "Never")}</h3><p>{t("De rebond, de clignotement, d'apparition automatique à chaque section. Si l'on demande moins de mouvement, tout est en place dès le début.", "Bounce, blink, or make every section fade in. When less motion is asked for, everything is in place from the start.")}</p></div></div>''', t("Le mouvement", "Motion"))

# 16 voice
pairs = [(t("Libérez tout le potentiel de votre setup audio.", "Unleash the full potential of your audio setup."), t("Votre micro est prêt en une minute.", "Your microphone is ready in a minute.")),
         (t("Une erreur est survenue.", "An error occurred."), t("La console ne répond plus. Rebranchez son câble USB.", "The console stopped answering. Plug its USB cable in again.")),
         (t("Êtes-vous sûr ?", "Are you sure?"), t("Vider ce pad ? Vous pourrez annuler.", "Clear this pad? You can undo it."))]
page(f'''<h2>{t("On parle comme à quelqu'un qui enregistre", "We talk to someone who is recording")}</h2>
<table class="voice"><tr><th>{t("On n'écrit pas", "We do not write")}</th><th>{t("On écrit", "We write")}</th></tr>''' + ''.join(f'<tr><td>{a}</td><td>{b}</td></tr>' for a, b in pairs) +
     f'''</table><div style="position:absolute;left:96px;right:96px;bottom:104px;display:grid;grid-template-columns:repeat(3,1fr);gap:60px"><p>{t("Les mots de la console : canal, pad, banque, écoute, scène. Pas ceux du code.", "The words of the console: channel, pad, bank, listen, show. Not those of the code.")}</p>
<p>{t("Des phrases courtes, avec une majuscule au début. Ni capitales partout, ni tiret long, ni point d'exclamation.", "Short sentences, with a capital at the start. No all capitals, no long dashes, no exclamation marks.")}</p>
<p>{t("Toujours honnête : ce qui n'est pas prêt est dit « en préparation ».", "Always honest: what is not ready is said to be in preparation.")}</p></div>''', t("La voix", "Voice"))

# 17 applications
dock = ''.join(svg(pad(0, 0, 100, c), 62, '0 0 100 100') for c in ('#ff7139', '#1a73e8')) + svg(mark(), 66) + ''.join(svg(pad(0, 0, 100, c), 62, '0 0 100 100') for c in ('#5865f2', '#1db954'))
page(f'''<div style="position:absolute;inset:0;display:grid;grid-template-columns:1.25fr 1fr;grid-template-rows:1fr 1fr">
<div style="background:#fff;position:relative;overflow:hidden"><div style="position:absolute;right:-250px;top:-250px;width:660px">{svg(mark())}</div><div style="position:absolute;left:64px;bottom:44px;width:400px">{horiz("light")}<p style="margin:16px 0 0;font-size:22px">{t("Votre RØDECaster Pro II, sur votre ordinateur.", "Your RØDECaster Pro II, on your computer.")}</p></div></div>
<div style="background:{INK};display:grid;place-items:center"><div style="display:flex;gap:22px;align-items:center;background:#2a2a30;padding:18px 24px;border-radius:26px">{dock}</div></div>
<div style="background:#f5f5f7;display:grid;place-items:center"><div style="width:660px;background:#fff;border-radius:40px;padding:14px 14px 14px 26px;display:flex;align-items:center;gap:30px;font-size:17px"><div style="width:170px">{horiz("light")}</div><span style="margin-left:auto">{t("Découvrir", "Discover")}</span><span>{t("Aide", "Help")}</span><span class="btn" style="padding:11px 22px;font-size:17px">{t("Télécharger", "Download")}</span></div></div>
<div style="background:{ACTION};display:grid;place-items:center"><div style="background:#fff;border-radius:50%;width:330px;height:330px;display:grid;place-items:center"><div style="width:210px">{stack("light")}</div></div></div></div>''')

# 18 files
files = [("openstentor-horizontal-light-background.svg", t("Logo sur fond clair", "Logo on a light ground")), ("openstentor-horizontal-dark-background.svg", t("Logo sur fond sombre", "Logo on a dark ground")), ("openstentor-stacked-*.svg", t("Logo vertical", "Stacked logo")), ("openstentor-mark.svg", t("Insigne, à partir de 40 px", "Mark, from 40 px")), ("openstentor-mark-small.svg", t("Insigne sous 40 px", "Mark under 40 px")), ("openstentor-mark-one-colour.svg", t("Une seule couleur", "One colour")), ("openstentor-mark-animated.svg", t("Insigne animé", "Animated mark")), ("openstentor-voice.svg", t("La Voix", "The Voice")), ("tokens.css, tokens.json", t("Couleurs, tailles, durées", "Colours, sizes, durations"))]
page(f'''<div class="two" style="align-items:start"><div><h2>{t("Les fichiers", "The files")}</h2><p class="lead">assets/logo</p>
<table class="files">''' + ''.join(f'<tr><td>{d}</td><td>{f}</td></tr>' for f, d in files) + f'''</table></div>
<div><h2>{t("Les mentions", "Legal")}</h2><p>{t("OpenStentor est un projet indépendant. Il n'est ni affilié à RØDE Microphones, ni approuvé ou soutenu par cette société. RØDE et RØDECaster sont des marques de leur propriétaire.", "OpenStentor is an independent project. It is not affiliated with, endorsed by or supported by RØDE Microphones. RØDE and RØDECaster are trademarks of their owner.")}</p>
<p>{t("Cette phrase accompagne tout support public. Le nom RØDECaster sert seulement à dire avec quoi OpenStentor fonctionne, jamais à côté de notre logo comme s'il s'agissait d'un seul produit.", "This sentence goes with every public document. The name RØDECaster only says what OpenStentor works with, and never sits beside our logo as if they were one product.")}</p>
<p>{t("La police Radio Canada est distribuée sous licence SIL Open Font.", "The Radio Canada typeface is distributed under the SIL Open Font License.")}</p></div></div>''', t("Les fichiers", "Files"))

css = f'''@font-face{{font-family:RC;src:url("{uri(ROOT / 'crates/ui/ui/fonts/RadioCanada.ttf')}");font-weight:300 700}}
@page{{size:1600px 900px;margin:0}}*{{box-sizing:border-box}}body{{margin:0;font:19px/1.5 RC;color:{INK};-webkit-print-color-adjust:exact;print-color-adjust:exact}}
section{{position:relative;width:1600px;height:900px;padding:72px 96px;overflow:hidden;page-break-after:always;background:#fff}}
h1,h2{{font-weight:700;letter-spacing:-.025em;line-height:1.02;margin:0}}h1{{font-size:96px}}h2{{font-size:56px}}h3{{font-size:21px;margin:26px 0 4px}}p{{margin:10px 0}}
.lead{{font-size:26px;line-height:1.42;color:#6e6e73;margin:28px 0}}.two{{display:grid;grid-template-columns:1fr 1fr;gap:90px;height:100%;align-items:center}}.center{{height:100%;display:grid;place-items:center}}
.note{{position:absolute;font-size:17px;line-height:1.4;margin:0}}.cap{{position:absolute;margin:0}}
footer{{position:absolute;left:96px;right:96px;bottom:40px;display:flex;justify-content:space-between;font-size:15px;color:#6e6e73}}
dt{{font-weight:700;font-size:21px;margin-top:24px}}dd{{margin:2px 0 0;color:#4a4a50}}.half{{padding:0 44px;display:flex;flex-direction:column;justify-content:center;position:relative}}.half p{{position:absolute;left:44px;right:44px;bottom:60px;margin:0}}
table{{border-collapse:collapse;width:100%;font-variant-numeric:tabular-nums}}td,th{{text-align:left;padding:11px 14px 11px 0;border-bottom:1px solid #e3e3e8;vertical-align:top}}th{{font-weight:700}}td i{{display:inline-block;width:26px;height:26px;border-radius:8px;vertical-align:-7px;margin-right:14px}}td em{{font-style:normal;color:#6e6e73;margin-left:14px;font-size:16px}}
.voice{{margin-top:56px;font-size:28px;line-height:1.35}}.voice td{{padding:22px 40px 22px 0;width:50%}}.voice td:first-child{{color:#8a8a91}}.voice td:last-child{{font-weight:700}}.files td{{font-size:17px}}.files td:last-child{{color:#6e6e73}}
.btn{{display:inline-block;background:{ACTION};color:#fff;font-weight:700;font-size:22px;padding:15px 32px;border-radius:40px}}.shape p{{white-space:nowrap}}.shape{{height:270px;display:flex;align-items:flex-end;overflow:visible}}.shape svg{{max-height:260px}}'''
html = ''.join(pages)
if FR:
    import re
    html = re.sub(r'(?<=[\w»)]) ([:;?!»%])(?=[\s<.,]|$)', '\u00a0\\1', html)
    html = html.replace('« ', '«\u00a0').replace("'", '’') if False else html.replace('« ', '«\u00a0')
    html = re.sub(r"(?<=[a-zA-Zéè])'(?=[a-zA-ZéèêàÉ])", '’', html)
pages = [html]
out = pathlib.Path(sys.argv[2]) / f'brand-{sys.argv[1]}.html'
out.write_text(f'<!doctype html><html lang="{sys.argv[1]}"><meta charset="utf-8"><title>OpenStentor</title><style>{css}</style>{"".join(pages)}</html>')

if FR:
    anim = ''.join(bar(A(i), R0, R0 + h, W, CC[i], f'class="b" pathLength="1" style="--d:{DELAY + i * STEP:.2f}s"') for i, h in enumerate(H13))
    (ROOT / 'assets/logo/openstentor-mark-animated.svg').write_text(f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512"><style>.b{{stroke-dasharray:1 2;animation:g {GROW}s cubic-bezier(.16,1,.3,1) var(--d) backwards}}.k{{transform-origin:256px 256px;animation:t {KNOB}s cubic-bezier(.16,1,.3,1) backwards}}@keyframes g{{from{{stroke-dashoffset:1;opacity:0}}}}@keyframes t{{from{{transform:rotate(-270deg)}}}}@media(prefers-reduced-motion:reduce){{.b,.k{{animation:none}}}}</style>{anim}<circle cx="256" cy="256" r="{KR}" fill="{INK}" stroke="{EDGE}" stroke-width="8"/><g class="k">{bar(-45, 36, 76, 36, "#fff")}</g></svg>\n''')
    (ROOT / 'assets/logo/openstentor-voice.svg').write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1412 300">{voices}</svg>\n')
    tok = {'color': {'ink': INK, 'graphite': '#6e6e73', 'mist': '#f5f5f7', 'paper': '#ffffff', 'action': ACTION, 'violet': '#7a2bff', 'blue': '#1f7bff', 'teal': '#10c4b0', 'green': '#22c55e', 'sun': '#ffb300', 'coral': '#ff5240', 'raspberry': '#ec2d9c'},
           'bars': CC, 'font': {'family': 'Radio Canada', 'tracking-headline': '-0.025em', 'leading-headline': '1.02'}, 'shape': {'pad-radius': '28%', 'angle': '45deg', 'opening': '62deg'},
           'duration': {'key': '120ms', 'panel': '400ms', 'logo': '1200ms'}, 'easing': {'arrive': 'cubic-bezier(0.16, 1, 0.3, 1)'}}
    (ROOT / 'assets/logo/tokens.json').write_text(json.dumps(tok, indent=2) + '\n')
    lines = [f'  --os-{k}: {v};' for k, v in tok['color'].items()] + [f'  --os-bar-{i + 1}: {c};' for i, c in enumerate(CC)]
    for grp in ('font', 'shape', 'duration', 'easing'):
        lines += [f'  --os-{grp}-{k}: {json.dumps(v) if k == "family" else v};' for k, v in tok[grp].items()]
    (ROOT / 'assets/logo/tokens.css').write_text(':root {\n' + '\n'.join(lines) + '\n}\n')
