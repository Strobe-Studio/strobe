# Grids and tile maps

The first full games made with Strobe are isometric and built from tiles, so this comes before them, not after.

## Grids and snapping, while drawing

Part of the vector tools, for any scene, clip or board.

- **Kinds:** square, isometric (2:1 as in most tile games, or true 30 degrees), and free, with its own angles and spacing. Size, divisions, colour and starting point can be set. A few presets, such as 64 by 32.
- **Planes, as in Affinity:** on an isometric grid the user picks top, left or right. Rectangles, ellipses, lines, text and pasted art then lie on that plane. "Fit to plane" puts flat art on it, and can take it off again.
- **Snapping** to grid, guides, the page, and other shapes' edges, middles and points, each with its own switch. A held key turns snapping off for the moment. Lines show what is being snapped to.
- The grid is saved with the file and never exported.

## Maps

A map is data, not a picture. It is saved in `levels/` as text an agent can read and write: rows of characters with a legend for each layer, and a list of objects with their place and settings.

- **One map, any view.** The rows and columns are the same for a square and an isometric game. The view is a setting: square or isometric, tile width and height, and the height of one step up. Game code counts in columns and rows and asks the map where that is on the screen.
- **Tiles are clips or pictures** from the library, so a tile can be vector, pixel or both, can move, and can have settings. A tile set lists them with their properties in a table: can be walked on, height, cost, whatever the game needs. Many tiles may come from one clip, each with other settings.
- **Tall things** stand on the tile at their foot and may cover several tiles.
- **What is in front** is worked out by the player from column, row and height, for tiles and moving characters together. Things wider than one tile need care: test them on their own.
- **Large maps** draw only what is on the screen.
- **Edges that fit themselves:** paint grass and water, and the right shore tiles are chosen by rules.

## What stands on a map

- **Objects** are clips at a place. **Places** have no clip: a start, a goal, a trap. Both have a kind, settings and values for the game, and can point at each other.
- **Kinds** (`levels/kinds.yaml`) say once what a guard or a start is: its look, its settings with their types, what they are at first. A map keeps only what differs.
- **Stand-ins:** a place shows something in the editor, such as a soldier where one starts. A game never draws them.
- **Paths** are points on the map, open or closed: a round to walk, a shape that is not made of whole cells.
- **Picture layers** lie behind or in front, and may move slower than the map. **Groups** hide a whole floor at once.

## Looking at it

A map opens as a map. Over it one can show any column of its tile set (walk, see, cost, or whatever a game has), the heights, or what can be reached from a cell. Nothing is built in by name, so a new game needs no new editor. What has no picture yet is shown as a plain box with its letters.

## Tiled

Maps come from and go to Tiled, by its public description of the format. Not yet: hexagonal and staggered maps, several maps side by side as one world.

## The map editor

Pencil, rectangle, fill, brushes with chance, terrain, eraser, picker, select and copy, stamps of several tiles, height up and down, layers, objects with their settings, and undo. The pointer picks the right tile on slopes and behind tall things. Play starts at any tile. An agent can make a map, or fill in a selected area.

## Where the code lives

Reading, writing, painting, filling, edge rules, picking and undo are their own crate, `strobe-map`, with no window. A finished game reads maps with it, so it is Apache-2.0 like the player and must not depend on `strobe-core`.

Map making for players inside finished games is not planned.
