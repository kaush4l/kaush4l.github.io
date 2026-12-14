The frame every page sits in: how tall its rows are, how wide its columns,
how far the person may drag them, and whether a column floats over the
content. Sizes are px. Pages say only what goes in each region; this file
says how the regions behave, for every page at once.

The résumé is one page read by scrolling: the content alone, centred, no
wider than `size-page`, its sections in bands of their own colour. The
start and end columns show nothing, so they take no room; the header keeps
the templates (each a page: the same data, another order and another
look), the theme and its light or dark.

## header
- height: 44
- shows: pages, themes, variations

## start
- width: 340
- min: 260
- max: 420
- resizable: no

## content
- min: 280

## end
- width: 280
- min: 200
- max: 480
- resizable: yes

## footer
- height: 40
