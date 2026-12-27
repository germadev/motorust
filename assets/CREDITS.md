# Asset credits

The game's own content (this folder). The textures, the maps of the Moon,
the Earth and the Milky Way, the font and the gamepads' art are the
engine's, credited in its [assets/CREDITS.md](https://github.com/jgermade/motorust-engine/blob/main/assets/CREDITS.md)
(jgermade/motorust-engine).

## Models

The bikes and their riders (`models/shogun`, `models/kraken`, `models/falcon`,
`models/stiletto`, `models/azura`, `models/legend`, `models/cobra` and
`models/ronin`) were made by the project's author with
[Meshy](https://www.meshy.ai) from their own design sheets, and the riders use
the skeleton from Meshy's auto-rigging. The originals are attached to the
repository's [model releases](https://github.com/germadev/motorust/releases);
`tools/import_models.py` splits them into parts, scales them to the game's
measurements and downsizes their textures.

The trees (`models/trees/`: stone pine, cypress, olive, tall forest tree,
leafy broadleaf, maritime pine, poplar, almond, Nordmann fir, and the
Japanese momiji, ginkgo, sakura, black pine, sugi and bamboo, and the Chinese pine, wild apricot and
autumn oak) were made by
the project's author with [Meshy](https://www.meshy.ai);
`tools/import_trees.py` stands them on the ground at the game's sizes and puts
their colour textures together.

The props of feudal Japan (`models/props/`: the great torii, the castle keep,
the temple hall and its pagoda, the shrine on stilts, the ancient and the
great maple, the torii of the corridor, a log torii, a wayside shrine, a
Jizō, a komainu, bronze and stone lanterns, a memorial stone, a brazier, a
supply pile, a fishing boat, a minka and a water wheel) were made by the
project's author with [Meshy](https://www.meshy.ai), the originals attached
to the repository's [assets release](https://github.com/germadev/motorust/releases/tag/assets_pj);
`tools/import_props.py` mends those that came out wrong, stands them on the
ground at the game's sizes and puts their colour textures together.

The toys of the toy store (`models/toys/`: a big and a small castle of
bricks, a pirate ship, an electric train's locomotive, coach and freight
wagon, a teddy bear, a tin robot, a rubber duck, a spinning top, a biplane,
a helicopter, a plush giraffe, a doll's house, a fire engine, a mechanical
pegasus, a crocodile monster truck, a garage playset, a railway station, a
tunnel mountain, a rocking horse, a nutcracker, and in `models/toys2/` a
dump truck, a teepee, a tyrannosaurus, a rocket, a toy chest, a
jack-in-the-box, a xylophone, a giant robot, a checkout counter, a
shopping trolley and a potted plant) were made
by the project's author with
[Meshy](https://www.meshy.ai); `tools/import_toys.py` stands them on the
ground at the game's sizes, turns those made facing sideways and puts their
colour textures together.

The flowers, the lawn in flower and the snow are painted in code.


- The hover bikes (`assets/models/*_hover/`): made with Meshy by the author, prepared by `tools/import_hoverbike.py`.
- "Apex Velocity" (`assets/music/apex_velocity.mp3`), Puerto Neón's song: provided by the author.
- "Redline Horizon" (`assets/music/redline_horizon.mp3`), Lomo del Dragón's song: provided by the author.
- The motocross bikes and their riders (`assets/models/*_mx/`): made with Meshy by the author, prepared by `tools/import_models.py --motocross`.
- The motocross circuit's props (`assets/models/motocross/`): made with Meshy by the author, prepared by `tools/import_motocross.py`.
- The Great Wall circuit's props (`assets/models/great_wall/`): made with Meshy by the author, prepared by `tools/import_wall.py`.
- Space Station's props (`assets/models/space_station/`, not used by the game): made with Meshy by the author, prepared by `tools/import_space.py`.
- Gold Mine's props (`assets/models/gold_mine/`): made with Meshy by the author, prepared by `tools/import_gold_mine.py`.
- La Bahía's and Turbo Bay's props (`assets/models/bay/`): made with Meshy by the author, prepared by `tools/import_bay.py`.
- Loop Island's props (`assets/models/loop_island/`): made with Meshy by the author, prepared by `tools/import_loop_island.py`.
- Puerto Neón's props (`assets/models/neon/`): made with Meshy by the author, prepared by `tools/import_neon.py`. Their GLBs, the hover bikes' and the song are attached to the release [Assets-NeonPort](https://github.com/germadev/motorust/releases/tag/Assets-NeonPort).
- The Frozen Canyon's props (`assets/models/canyon/`): made with Meshy by the author, prepared by `tools/import_canyon.py`.
- The Caldera's props (`assets/models/caldera/`): made with Meshy by the author, prepared by `tools/import_caldera.py`.
- The city in the clouds' props (`assets/models/clouds/`): made with Meshy by the author, prepared by `tools/import_clouds.py`.
- The stadium supercross's props (`assets/models/supercross/`): made with Meshy by the author, prepared by `tools/import_supercross.py`; the pictures of its fans, from those models, and of its screens are drawn by `tools/make_supercross_pictures.py`.
- The letters of Tokio de Noche's signs (`assets/textures/tokyo_signs.png`): drawn by `tools/tokyo_signs.py` with the IPA Gothic font (IPA Font License 1.0); the font itself is not in the game.
- The boxes and signs of Juguetería's shop (`assets/textures/shop_prints.jpg`): drawn by `tools/shop_pictures.py`, their words set in the Inter font (SIL Open Font License 1.1).
