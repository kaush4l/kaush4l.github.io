The person: where and what they look for, the name as large as the page
allows, the role, the one sentence to leave with, the facts at a glance, and every way to
reach them.

## values
- name: text
- role: text
- line: text
- place: text
- email: text
- github: text
- linkedin: text
- resume: text
- facts: list

## elements
- label.kicker: {place}
- label.name: {name}
- label.heading: {role}
- label.statement: {line}
- row
  - tag.primary: {facts}
- row
  - link: Email
    - address: {email}
  - link: GitHub
    - address: {github}
  - link: LinkedIn
    - address: {linkedin}
  - link: Résumé PDF
    - address: {resume}
