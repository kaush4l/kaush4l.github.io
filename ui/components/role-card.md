One job on the timeline: its dates beside the rail, then on the rail the
title, the company in the accent, what the work was and its three
strongest results, then the tools.

## values
- title: text
- company: text
- via: text, optional
- period: text
- where: text, optional
- about: text
- first: text, optional
- second: text, optional
- third: text, optional
- uses: list

## elements
- row
  - label.year: {period}
  - card.rail
    - label.title: {title}
    - label.accent: {company}
      - secondary: {via}
    - label.meta: {where}
    - label: {about}
    - label: {first}
    - label: {second}
    - label: {third}
    - row
      - tag.quiet: {uses}
