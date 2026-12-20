# Architecture

The workspace separates shared foundations, gameplay features, and the executable. Each feature owns its ECS components and systems; cross-feature communication should use shared data, Bevy messages, or narrow public interfaces. The `game` crate composes plugins and owns application-level configuration.

## Initial frame flow

`Input -> Movement -> Camera`

The prototype currently uses Bevy's frame update and transform movement. Add fixed-step physics and collision-aware character control before building parkour, combat, or vehicles on top of it.

## World direction

Keep authored/procedural world data separate from spawned entities. The first scene is a fixed blockout district; chunk streaming should follow only after player control, physics, and asset loading are established.
