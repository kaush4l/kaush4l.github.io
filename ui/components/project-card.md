One project as a tile: what kind of thing it is and the year, its name,
what it does, where its source is, and what it is made with.

## values
- title: text
- kind: text
- year: text
- about: text
- address: text, optional
- uses: list

## elements
- card.filled
  - label.kicker: {year}
  - label.title: {title}
  - label.meta: {kind}
  - label: {about}
  - row
    - tag.small: {uses}
  - link: Source
    - address: {address}
