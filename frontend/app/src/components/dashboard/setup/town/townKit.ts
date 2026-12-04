import {
  BoxGeometry,
  CylinderGeometry,
  ExtrudeGeometry,
  Group,
  IcosahedronGeometry,
  Mesh,
  MeshLambertMaterial,
  type Object3D,
  Shape,
} from 'three'
import { townColors as C } from './palette'

export function rounded(w: number, d: number, r: number) {
  const s = new Shape()
  const [x0, z0, x1, z1] = [-w / 2, -d / 2, w / 2, d / 2]
  s.moveTo(x0 + r, z0)
  s.lineTo(x1 - r, z0)
  s.quadraticCurveTo(x1, z0, x1, z0 + r)
  s.lineTo(x1, z1 - r)
  s.quadraticCurveTo(x1, z1, x1 - r, z1)
  s.lineTo(x0 + r, z1)
  s.quadraticCurveTo(x0, z1, x0, z1 - r)
  s.lineTo(x0, z0 + r)
  s.quadraticCurveTo(x0, z0, x0 + r, z0)
  return s
}

/** Mesh helpers that share one geometry per primitive and one material per colour. */
export function townKit() {
  const materials = new Map<string, MeshLambertMaterial>()
  const mat = (color: string) => {
    let m = materials.get(color)
    if (!m) {
      m = new MeshLambertMaterial({ color })
      materials.set(color, m)
    }
    return m
  }
  const unitBox = new BoxGeometry(1, 1, 1)
  const unitCylinder = new CylinderGeometry(1, 1, 1, 18)
  const leaf = new IcosahedronGeometry(1, 1)
  const trunk = new CylinderGeometry(0.22, 0.32, 1, 8)

  const box = (
    g: Object3D,
    x: number,
    y: number,
    z: number,
    w: number,
    h: number,
    d: number,
    c: string,
  ) => {
    const m = new Mesh(unitBox, mat(c))
    m.position.set(x, y + h / 2, z)
    m.scale.set(w, h, d)
    g.add(m)
    return m
  }
  const cyl = (g: Object3D, x: number, y: number, z: number, r: number, h: number, c: string) => {
    const m = new Mesh(unitCylinder, mat(c))
    m.position.set(x, y + h / 2, z)
    m.scale.set(r, h, r)
    g.add(m)
    return m
  }
  const slab = (
    g: Object3D,
    x: number,
    z: number,
    w: number,
    d: number,
    r: number,
    h: number,
    c: string,
    y = 0,
  ) => {
    const geo = new ExtrudeGeometry(rounded(w, d, r), { depth: h, bevelEnabled: false })
    geo.rotateX(-Math.PI / 2)
    const m = new Mesh(geo, mat(c))
    m.position.set(x, y, z)
    g.add(m)
    return m
  }
  const house = (
    g: Object3D,
    x: number,
    z: number,
    w: number,
    d: number,
    h: number,
    tone: string,
    gable: boolean,
  ) => {
    box(g, x, 0, z, w, h, d, tone)
    if (gable) {
      const rise = Math.min(w, d) * 0.4
      const span = d + 0.5
      const tri = new Shape()
      tri.moveTo(-span / 2, 0)
      tri.lineTo(span / 2, 0)
      tri.lineTo(0, rise)
      tri.closePath()
      const prism = new ExtrudeGeometry(tri, { depth: w + 0.4, bevelEnabled: false })
      prism.translate(0, 0, -(w + 0.4) / 2)
      prism.rotateY(Math.PI / 2)
      const m = new Mesh(prism, mat(C.gable))
      m.position.set(x, h, z)
      g.add(m)
    } else {
      box(g, x, h, z, w + 0.2, 0.25, d + 0.2, C.roof)
    }
    const floors = Math.max(1, Math.round(h / 2.4))
    for (let f = 0; f < floors; f++) {
      const y = 0.9 + f * (h / floors)
      for (let k = 0; k < Math.floor(d / 1.6); k++)
        box(g, x + w / 2 + 0.04, y, z - d / 2 + 1 + k * 1.6, 0.08, 0.8, 0.6, C.window)
      for (let k = 0; k < Math.floor(w / 1.6); k++)
        box(g, x - w / 2 + 1 + k * 1.6, y, z + d / 2 + 0.04, 0.6, 0.8, 0.08, C.window)
    }
  }
  const tree = (g: Object3D, x: number, z: number, s: number) => {
    const t = new Group()
    t.position.set(x, 0, z)
    g.add(t)
    const stem = new Mesh(trunk, mat(C.trunk))
    stem.position.y = 1
    stem.scale.y = 2
    t.add(stem)
    const crowns = [
      [0, 3, 0, 1.3, C.canopy],
      [0.7, 2.75, 0.45, 0.9, C.canopyLit],
      [-0.6, 2.8, -0.5, 0.85, C.canopyLit],
      [0.1, 3.7, -0.2, 0.8, C.canopyLit],
    ] as const
    for (const [a, b, c, r, color] of crowns) {
      const l = new Mesh(leaf, mat(color))
      l.position.set(a * s, b * s, c * s)
      l.scale.setScalar(r * s)
      t.add(l)
    }
    return t
  }
  const pit = (g: Object3D, x: number, z: number) => {
    cyl(g, x, 0, z, 1.35, 0.18, C.pitKerb)
    cyl(g, x, 0.18, z, 1.05, 0.08, C.soil)
  }
  return { mat, unitBox, box, cyl, slab, house, tree, pit }
}
