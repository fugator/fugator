---
type: rule
id: MODEL-36
title: "Wo eine Ecke steht"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-36 Wo eine Ecke steht

> Stehen die Gelenke im Raum des Modells in den Lagen W, steht eine Ecke e ihres Teils dort an der Summe der wk · `(place (compose W[jk] bind[jk]) e.pos)` über k von 0 bis 3.

Satz N36 ([[ADR-0200]]). So bewegt sich die Haut mit den Gelenken. Am Arm bei (0, 0, 0) hängt die Hand bei (1, 0, 0). Eine Ecke bei (1.5, 0, 0) hängt ganz an der Hand; in der Ruhelage steht sie, wo sie in der Datei steht, und dreht sich der Arm um 90° um z, steht sie bei (0, 1.5, 0). Was hier `steht` heißt, schreibt im Programm, wer die Figur zeichnet, meist in `:vertex`:

```fuga clean value=[true|true]
(defop lagen [(m Model) (haltung (List Pose))] -> (List Pose)
  (fold (list Pose) (range (count m.joints))
    (fn [fertig i]
      (match (at m.joints i)
        ((Some g) (let [l (or-else (at haltung i) g.rest)]
                    (append fertig [(match (at fertig g.parent) ((Some e) (compose e l)) ((None) l))])))
        ((None) fertig)))))
(defop zug [(w (List Pose)) (bind (List Pose)) (j Int) (g Float) (p Vec3)] -> Vec3
  (* g (place (compose (or-else (at w j) (pose)) (or-else (at bind j) (pose))) p)))
(defop steht [(w (List Pose)) (bind (List Pose)) (e Corner)] -> Vec3
  (+ (zug w bind e.j0 e.w0 e.pos) (zug w bind e.j1 e.w1 e.pos) (zug w bind e.j2 e.w2 e.pos) (zug w bind e.j3 e.w3 e.pos)))
(Model puppe :file "puppe.fbx")
(let [m (model puppe)
      bind [(pose) (pose :pos (vec3 -1.0 0.0 0.0))]
      e (Corner :pos (vec3 1.5 0.0 0.0) :normal (vec3 0.0 0.0 1.0) :uv (vec2 0.0 0.0) :j0 1 :j1 0 :j2 0 :j3 0 :w0 1.0 :w1 0.0 :w2 0.0 :w3 0.0)
      ruhe (for-each [g m.joints] g.rest)
      gebeugt [(pose :rot (turn (vec3 0.0 0.0 1.0) 1.5707963)) (pose :pos (vec3 1.0 0.0 0.0))]]
  [(< (length (- (steht (lagen m ruhe) bind e) (vec3 1.5 0.0 0.0))) 0.000001)
   (< (length (- (steht (lagen m gebeugt) bind e) (vec3 0.0 1.5 0.0))) 0.000001)])
;; @ 0 puppe (Model :joints [(Joint :name "arm" :parent -1 :rest (pose)) (Joint :name "hand" :parent 0 :rest (pose :pos (vec3 1.0 0.0 0.0)))])
```

Zwei Gelenke mit halbem Gewicht ziehen die Ecke in die Mitte: in Ruhe bei (1.5, 0, 0), eines bleibt stehen und eines schiebt sie um 1 nach oben:

```pycon
>>> skinned([((1.0, 0.0, 0.0, 0.0), (0.0, 0.0, 0.0)), ((1.0, 0.0, 0.0, 0.0), (0.0, 1.0, 0.0))], (0.5, 0.5), (1.5, 0.0, 0.0))
(1.5, 0.5, 0.0)
```

## Modell

```python
def skinned(poses, weights, p):
    """Where a corner at p stands; poses: (rotation, place) of compose W bind for each of its joints."""
    moved = [at_pose(pose_value(pos, rot, 1.0), p) for rot, pos in poses]
    return tuple(sum(w * m[k] for w, m in zip(weights, moved)) for k in range(3))
```
