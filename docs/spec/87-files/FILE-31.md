---
type: rule
id: FILE-31
title: "Welche Dateien zählen"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-31 Welche Dateien zählen

> Zu einem `Images` gehören die Dateien, die unmittelbar in seinem Ordner liegen und deren Endung der Host als Bild kennt.

Satz N31 zu P10 ([[ADR-0133]]). Dateien wie `.DS_Store`, die ein Rechner von selbst anlegt, und Unterordner stören damit nicht. Welche Endungen der Host kennt, sagt sein Handbuch; das Modell nimmt PNG, JPEG und WebP.

```fuga clean value=2
(Images bilder :folder "fotos/" :watch true)
(count bilder)
;; @ 0 bilder (Images :size 1 1 :names "a.jpg" "b.PNG" ".DS_Store" "liste.txt" "alt/c.jpg")
```

```pycon
>>> [in_the_folder(name) for name in ('a.jpeg', 'b.webp', 'jpg', 'c.jpg.txt', 'alt/c.jpg')]
[True, True, False, False, False]
```

## Modell

```python
def in_the_folder(name):
    """Is this path, from the folder on, a file directly in it whose ending the host knows as a picture?"""
    return '/' not in name and name.lower().endswith(('.png', '.jpg', '.jpeg', '.webp'))


def pictures_in(folder):
    """(name, number) for the pictures of a folder in their order (FILE-33); the number is that of the line of the script."""
    found = [(name, k) for k, name in enumerate(folder.names) if in_the_folder(name) and name not in folder.unreadable]    # FILE-32
    return sorted(found, key=lambda picture: in_order(picture[0]))
```
