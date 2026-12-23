---
type: rule
id: FILE-62
title: "Wie ein Text in der Datei steht"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-62 Wie ein Text in der Datei steht

> Ein Text ist UTF-8, und wenn er das nicht ist, Windows-1252; eine Marke der Byte-Reihenfolge an seinem Anfang gehört nicht zu ihm.

Satz N62 zu P13 ([[ADR-0133]]). Das Byte FC allein ist `ü`:

```pycon
>>> text_in_bytes(b'F\xfchrung'), text_in_bytes('Führung'.encode('utf-8')), text_in_bytes(b'\x80 5')
('Führung', 'Führung', '€ 5')
>>> text_in_bytes(b'\xef\xbb\xbfum;was'), text_in_bytes(b''), text_in_bytes(b'a\xef\xbb\xbf')
('um;was', '', 'a\ufeff')
>>> text_in_bytes(b'\xef\xbb\xbfF\xfchrung')
'Führung'
```

Fünf Bytes kennt Windows-1252 nicht; jedes ist das Zeichen mit seiner Nummer, wie in einem Browser:

```pycon
>>> text_in_bytes(b'\x81\xe4')
'\x81ä'
```

## Modell

```python
def text_in_bytes(data):
    """The text a file holds."""
    data = data.removeprefix(b'\xef\xbb\xbf')
    try:
        return data.decode('utf-8')
    except UnicodeDecodeError:
        return ''.join(bytes([b]).decode('cp1252', 'ignore') or chr(b) for b in data)
```
