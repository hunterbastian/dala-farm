use bevy::{prelude::*, render::camera::ScalingMode};

// ── Constants ─────────────────────────────────────────────────────────────────

const TILE: f32      = 2.0;
const MAP_W: i32     = 22;
const MAP_H: i32     = 22;
const SPEED: f32     = 5.5;
const DAY_SECS: f32  = 90.0;
const GROW_SECS: f32 = 22.0;

// ── Palette ───────────────────────────────────────────────────────────────────
// Dark fantasy — deep, muted, ancient. Farm = warm sanctuary vs dark world.

fn c(r: f32, g: f32, b: f32) -> Color { Color::srgb(r, g, b) }

// World
const GRASS:       (f32,f32,f32) = (0.20, 0.30, 0.14);
const SOIL:        (f32,f32,f32) = (0.22, 0.14, 0.08);
const WET_SOIL:    (f32,f32,f32) = (0.12, 0.07, 0.03);
const PATH_STONE:  (f32,f32,f32) = (0.30, 0.28, 0.25);
const DEEP_WATER:  (f32,f32,f32) = (0.10, 0.16, 0.28);
// Mountains
const MTN_DARK:    (f32,f32,f32) = (0.16, 0.17, 0.21);
const MTN_MID:     (f32,f32,f32) = (0.22, 0.23, 0.28);
const MTN_SNOW:    (f32,f32,f32) = (0.80, 0.82, 0.86);
// Stone
const STONE_DARK:  (f32,f32,f32) = (0.24, 0.22, 0.20);
const STONE_MID:   (f32,f32,f32) = (0.32, 0.30, 0.27);
// Wood
const WOOD_DARK:   (f32,f32,f32) = (0.22, 0.15, 0.09);
// Foliage
const LEAF_DARK:   (f32,f32,f32) = (0.14, 0.25, 0.10);
const LEAF_MID:    (f32,f32,f32) = (0.18, 0.32, 0.13);

// ── Tile / Crop / Tool ────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Default)]
enum Tile { #[default] Grass, Soil, WetSoil, Path, Water }

impl Tile {
    fn walkable(self) -> bool { !matches!(self, Tile::Water) }
    fn color(self) -> Color {
        let (r,g,b) = match self {
            Tile::Grass   => GRASS,
            Tile::Soil    => SOIL,
            Tile::WetSoil => WET_SOIL,
            Tile::Path    => PATH_STONE,
            Tile::Water   => DEEP_WATER,
        };
        c(r,g,b)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum CropKind { Wheat, Herb, Shroom }

impl CropKind {
    fn color(self) -> Color {
        match self {
            CropKind::Wheat => c(1.00, 0.88, 0.30), // bright gold
            CropKind::Herb  => c(0.28, 0.92, 0.45), // vivid emerald
            CropKind::Shroom=> c(0.78, 0.32, 0.95), // deep violet
        }
    }
    fn emissive(self) -> LinearRgba {
        match self {
            CropKind::Wheat => LinearRgba::new(0.8, 0.6, 0.0, 1.0),
            CropKind::Herb  => LinearRgba::new(0.0, 0.8, 0.2, 1.0),
            CropKind::Shroom=> LinearRgba::new(0.5, 0.0, 1.0, 1.0),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tool { Hoe, Can, Wheat, Herb, Shroom, Scythe }

impl Tool {
    fn all() -> &'static [Tool] {
        &[Tool::Hoe, Tool::Can, Tool::Wheat, Tool::Herb, Tool::Shroom, Tool::Scythe]
    }
    fn name(self) -> &'static str {
        match self {
            Tool::Hoe   => "Hoe",
            Tool::Can   => "Watering Can",
            Tool::Wheat => "Wheat Seeds",
            Tool::Herb  => "Herb Seeds",
            Tool::Shroom=> "Shroom Spores",
            Tool::Scythe=> "Scythe",
        }
    }
}

// ── Components ────────────────────────────────────────────────────────────────

#[derive(Component)]
struct Player {
    tool: Tool, tool_idx: usize,
    facing: Vec3, cooldown: f32,
    wheat: u32, herb: u32, shroom: u32, gold: u32,
}

#[derive(Component)]
struct CropComp {
    kind: CropKind, timer: f32,
    watered: bool, stage: u8,
    tx: i32, tz: i32,
}

#[derive(Component)] struct Particle { life: f32, vel: Vec3 }
#[derive(Component)] struct SunMarker;
#[derive(Component)] struct HudDay;
#[derive(Component)] struct HudTool;
#[derive(Component)] struct HudInv;

// ── Resources ─────────────────────────────────────────────────────────────────

#[derive(Resource)]
struct GameWorld {
    tiles: Vec<Tile>,
    crops: Vec<Option<Entity>>,
}

impl GameWorld {
    fn build() -> Self {
        let n = (MAP_W * MAP_H) as usize;
        let mut tiles = vec![Tile::Grass; n];
        // Border + cross paths
        for z in 0..MAP_H { for x in 0..MAP_W {
            if x==0||x==MAP_W-1||z==0||z==MAP_H-1 { tiles[(z*MAP_W+x) as usize]=Tile::Path; }
        }}
        for i in 0..MAP_H { tiles[(i*MAP_W+11) as usize]=Tile::Path; }
        for i in 0..MAP_W { tiles[(11*MAP_W+i) as usize]=Tile::Path; }
        // Dark pond
        for z in 14..20i32 { for x in 14..20i32 {
            tiles[(z*MAP_W+x) as usize]=Tile::Water;
        }}
        Self { tiles, crops: vec![None; n] }
    }
    fn idx(&self, x:i32, z:i32) -> Option<usize> {
        if x<0||z<0||x>=MAP_W||z>=MAP_H { None } else { Some((z*MAP_W+x) as usize) }
    }
    fn get(&self, x:i32, z:i32) -> Tile {
        self.idx(x,z).map(|i|self.tiles[i]).unwrap_or(Tile::Grass)
    }
    fn set(&mut self, x:i32, z:i32, t:Tile) {
        if let Some(i)=self.idx(x,z) { self.tiles[i]=t; }
    }
    fn walkable(&self, x:i32, z:i32) -> bool { self.get(x,z).walkable() }
}

#[derive(Resource)]
struct DayState { timer:f32, day:u32, tod:f32, new_day:bool }

impl DayState {
    fn boot() -> Self { Self { timer:DAY_SECS*0.22, day:1, tod:0.22, new_day:false } }
    fn tick(&mut self, dt:f32) {
        self.new_day = false;
        self.timer += dt;
        if self.timer >= DAY_SECS { self.timer -= DAY_SECS; self.day += 1; self.new_day = true; }
        self.tod = self.timer / DAY_SECS;
    }
    fn is_night(&self) -> bool { self.tod > 0.65 || self.tod < 0.10 }

    // (brightness 0..1, sky color)
    fn atmosphere(&self) -> (f32, Color) {
        let t = self.tod;
        match t {
            t if t < 0.10 => (0.05, c(0.03, 0.03, 0.10)),            // deep night
            t if t < 0.18 => {                                         // blood dawn
                let f=(t-0.10)/0.08;
                (0.05+f*0.25, c(0.28+f*0.20, 0.10+f*0.05, 0.08+f*0.05))
            }
            t if t < 0.25 => {                                         // sunrise
                let f=(t-0.18)/0.07;
                (0.30+f*0.25, c(0.48+f*0.08, 0.20+f*0.12, 0.12))
            }
            t if t < 0.55 => (0.56, c(0.28, 0.35, 0.46)),            // overcast day
            t if t < 0.65 => {                                         // dusk
                let f=(t-0.55)/0.10;
                (0.56-f*0.42, c(0.28+f*0.32, 0.35-f*0.22, 0.46-f*0.30))
            }
            t if t < 0.75 => {                                         // twilight
                let f=(t-0.65)/0.10;
                (0.14-f*0.09, c(0.60-f*0.50, 0.16-f*0.10, 0.16-f*0.08))
            }
            _ => (0.05, c(0.03, 0.03, 0.10)),                         // night
        }
    }

    fn sun_color(&self) -> Color {
        let t = self.tod;
        if      t < 0.18 { c(0.40, 0.20, 0.30) }  // pre-dawn: cold violet
        else if t < 0.28 { c(0.95, 0.45, 0.20) }  // sunrise: deep amber-red
        else if t < 0.55 { c(0.85, 0.88, 0.95) }  // overcast daylight: cold white
        else if t < 0.70 { c(0.95, 0.48, 0.18) }  // sunset: burning orange
        else             { c(0.20, 0.22, 0.40) }   // night: cold blue
    }
}

// ── Main ──────────────────────────────────────────────────────────────────────

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Dala Farm".into(),
                resolution: (1280.0, 720.0).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(c(0.03, 0.03, 0.10)))
        .insert_resource(GameWorld::build())
        .insert_resource(DayState::boot())
        .add_systems(Startup, setup)
        .add_systems(Update, (
            player_system,
            crop_system,
            day_night_system,
            particle_system,
            hud_system,
        ))
        .run();
}

// ── Setup ─────────────────────────────────────────────────────────────────────

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    world: Res<GameWorld>,
) {
    // ── Camera ────────────────────────────────────────────────────────────
    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical(26.0),
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(22.0, 30.0, 22.0 + 20.0)
            .looking_at(Vec3::new(22.0, 0.0, 22.0), Vec3::Y),
    ));

    // ── Sun ───────────────────────────────────────────────────────────────
    commands.spawn((
        SunMarker,
        DirectionalLight {
            color: c(0.85, 0.88, 0.95),
            illuminance: 5500.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, 0.6, 0.0)),
    ));

    // ── Ambient (always slightly dark — this is not a bright world) ───────
    commands.insert_resource(AmbientLight {
        color: c(0.55, 0.52, 0.65),
        brightness: 120.0,
    });

    // ── Ground tiles ──────────────────────────────────────────────────────
    let tile_mesh = meshes.add(Cuboid::new(TILE, 0.18, TILE));
    for z in 0..MAP_H {
        for x in 0..MAP_W {
            let tile = world.get(x, z);
            let y = match tile { Tile::Water => -0.07, Tile::Path => -0.03, _ => 0.0 };
            commands.spawn((
                Mesh3d(tile_mesh.clone()),
                MeshMaterial3d(materials.add(flat(tile.color()))),
                Transform::from_xyz(x as f32 * TILE, y, z as f32 * TILE),
            ));
        }
    }

    // ── Mountain ranges ───────────────────────────────────────────────────
    spawn_mountains(&mut commands, &mut meshes, &mut materials);

    // ── Stone walls around farm ───────────────────────────────────────────
    spawn_farm_walls(&mut commands, &mut meshes, &mut materials);

    // ── Standing stones ───────────────────────────────────────────────────
    for &(sx, sz, h, lean) in &[
        ( 2.0f32,  6.0f32, 2.8f32,  0.08f32),
        ( 2.0,    14.0,    2.2,     -0.06),
        (20.0,     4.0,    3.2,      0.05),
        (20.0,    17.0,    2.5,     -0.09),
        ( 6.0,    20.5,    1.9,      0.07),
        (15.0,    20.5,    2.4,     -0.05),
        ( 5.5,     1.5,    3.0,      0.10),
        (17.0,     1.5,    2.6,     -0.08),
    ] {
        spawn_standing_stone(&mut commands, &mut meshes, &mut materials,
            sx * TILE, sz * TILE, h, lean);
    }

    // ── Dark twisted trees ────────────────────────────────────────────────
    for &(tx, tz) in &[
        (1i32,2i32),(1,7),(1,12),(1,17),(1,20),
        (20,2),(20,7),(20,12),(20,17),
        (4,1),(9,1),(16,1),
        (4,20),(9,20),(16,20),
    ] {
        if world.get(tx,tz) != Tile::Water {
            spawn_dark_tree(&mut commands, &mut meshes, &mut materials,
                tx as f32*TILE, tz as f32*TILE);
        }
    }

    // ── Pond rocks ────────────────────────────────────────────────────────
    for &(px, pz) in &[
        (13.5f32,15.0f32),(13.5,18.5),(13.5,21.0),
        (20.5,15.0),(20.5,18.0),(20.5,21.0),
        (15.0,13.5),(18.0,13.5),(21.0,13.5),
        (15.0,21.5),(18.5,21.5),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.55, 0.40, 0.45))),
            MeshMaterial3d(materials.add(flat(c(STONE_DARK.0, STONE_DARK.1, STONE_DARK.2)))),
            Transform::from_xyz(px*TILE, 0.16, pz*TILE),
        ));
    }

    // ── Lily pads (pale, eerie) ───────────────────────────────────────────
    for &(px, pz) in &[
        (15.3f32,15.5f32),(16.9,16.3),(15.6,17.4),(17.5,15.9),(16.2,18.0),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.36, 0.04))),
            MeshMaterial3d(materials.add(flat(c(0.18, 0.38, 0.20)))),
            Transform::from_xyz(px*TILE, 0.05, pz*TILE),
        ));
    }

    // ── Ancient ruined arch (decorative) ─────────────────────────────────
    spawn_ruin_arch(&mut commands, &mut meshes, &mut materials, 1.5*TILE, 1.5*TILE);

    // ── Player ────────────────────────────────────────────────────────────
    let robe  = materials.add(flat(c(0.18, 0.14, 0.28))); // dark indigo robe
    let cloak = materials.add(flat(c(0.12, 0.10, 0.20))); // near-black cloak
    let skin  = materials.add(flat(c(0.82, 0.68, 0.52)));
    let hat   = materials.add(flat(c(0.10, 0.08, 0.18)));

    commands.spawn((
        Player {
            tool: Tool::Hoe, tool_idx: 0,
            facing: Vec3::NEG_Z, cooldown: 0.0,
            wheat: 0, herb: 0, shroom: 0, gold: 0,
        },
        Transform::from_xyz(6.0*TILE, 0.0, 6.0*TILE),
        Visibility::default(),
    )).with_children(|p| {
        // Cloak base (wide, dark)
        p.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.65, 0.85, 0.48))),
            MeshMaterial3d(cloak),
            Transform::from_xyz(0.0, 0.48, 0.0),
        ));
        // Robe body
        p.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.50, 0.78, 0.36))),
            MeshMaterial3d(robe),
            Transform::from_xyz(0.0, 0.50, 0.0),
        ));
        // Head
        p.spawn((
            Mesh3d(meshes.add(Sphere::new(0.21).mesh().ico(1).unwrap())),
            MeshMaterial3d(skin),
            Transform::from_xyz(0.0, 1.02, 0.0),
        ));
        // Hat brim
        p.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.30, 0.05))),
            MeshMaterial3d(hat.clone()),
            Transform::from_xyz(0.0, 1.25, 0.0),
        ));
        // Hat cone
        p.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.20, 0.40, 0.20))),
            MeshMaterial3d(hat),
            Transform::from_xyz(0.0, 1.50, 0.0),
        ));
        // Glowing rune on hat
        p.spawn((
            Mesh3d(meshes.add(Sphere::new(0.06).mesh().ico(0).unwrap())),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: c(0.40, 0.70, 1.00),
                emissive: LinearRgba::new(0.6, 1.2, 2.0, 1.0),
                ..default()
            })),
            Transform::from_xyz(0.0, 1.72, 0.0),
        ));
        // Staff
        p.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.07, 1.05, 0.07))),
            MeshMaterial3d(materials.add(flat(c(WOOD_DARK.0, WOOD_DARK.1, WOOD_DARK.2)))),
            Transform::from_xyz(0.34, 0.52, 0.0),
        ));
        // Staff crystal — glowing deep blue
        p.spawn((
            Mesh3d(meshes.add(Sphere::new(0.13).mesh().ico(1).unwrap())),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: c(0.30, 0.55, 1.00),
                emissive: LinearRgba::new(0.5, 1.0, 2.5, 1.0),
                ..default()
            })),
            Transform::from_xyz(0.34, 1.12, 0.0),
        ));
    });

    // ── HUD ───────────────────────────────────────────────────────────────
    commands.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::SpaceBetween,
        padding: UiRect::all(Val::Px(16.0)),
        ..default()
    }).with_children(|ui| {
        ui.spawn(Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            width: Val::Percent(100.0),
            ..default()
        }).with_children(|row| {
            row.spawn((
                HudDay,
                Text::new(""),
                TextFont { font_size: 22.0, ..default() },
                TextColor(c(0.90, 0.80, 0.55)),
            ));
            row.spawn((
                HudTool,
                Text::new(""),
                TextFont { font_size: 20.0, ..default() },
                TextColor(c(0.65, 0.78, 1.00)),
            ));
        });
        ui.spawn(Node {
            flex_direction: FlexDirection::Column,
            ..default()
        }).with_children(|bot| {
            bot.spawn((
                HudInv,
                Text::new(""),
                TextFont { font_size: 19.0, ..default() },
                TextColor(c(0.88, 0.82, 0.60)),
            ));
            bot.spawn((
                Text::new("WASD move  |  Space / F  use tool  |  Q / Z or 1–6  switch tool"),
                TextFont { font_size: 14.0, ..default() },
                TextColor(Color::srgba(0.8, 0.8, 0.8, 0.35)),
            ));
        });
    });
}

// ── Spawn helpers ─────────────────────────────────────────────────────────────

fn flat(color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        flat_shading: true,
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        ..default()
    }
}

fn spawn_mountains(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    // Peaks: (world_x, world_z, height, base_width)
    // Positioned behind (negative z) and to the sides of the map
    let peaks: &[(f32,f32,f32,f32)] = &[
        // Back range (north — appears at top of screen)
        (-8.0,  -14.0, 38.0, 7.0),
        ( 0.0,  -18.0, 48.0, 8.0),  // tallest central peak
        ( 8.0,  -12.0, 30.0, 6.0),
        (16.0,  -16.0, 42.0, 7.5),
        (24.0,  -10.0, 26.0, 5.5),
        (32.0,  -14.0, 36.0, 6.5),
        (40.0,  -12.0, 22.0, 5.0),
        (48.0,  -16.0, 34.0, 6.0),
        (56.0,  -10.0, 20.0, 5.0),
        // Far left range
        (-16.0,  4.0,  28.0, 5.5),
        (-14.0, 14.0,  34.0, 6.0),
        (-18.0, 24.0,  24.0, 5.0),
        (-12.0, 34.0,  30.0, 5.5),
        // Far right range
        ( 62.0,  4.0,  26.0, 5.0),
        ( 60.0, 16.0,  32.0, 6.0),
        ( 64.0, 28.0,  22.0, 5.0),
        ( 58.0, 36.0,  28.0, 5.5),
    ];

    let dark_mat  = materials.add(flat(c(MTN_DARK.0, MTN_DARK.1, MTN_DARK.2)));
    let mid_mat   = materials.add(flat(c(MTN_MID.0,  MTN_MID.1,  MTN_MID.2)));
    let snow_mat  = materials.add(flat(c(MTN_SNOW.0, MTN_SNOW.1, MTN_SNOW.2)));

    for &(px, pz, h, bw) in peaks {
        // Base mass
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(bw, h * 0.55, bw * 0.8))),
            MeshMaterial3d(dark_mat.clone()),
            Transform::from_xyz(px, h * 0.275, pz),
        ));
        // Middle band (slightly lighter)
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(bw * 0.72, h * 0.35, bw * 0.58))),
            MeshMaterial3d(mid_mat.clone()),
            Transform::from_xyz(px, h * 0.67, pz),
        ));
        // Snow cap
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(bw * 0.40, h * 0.14, bw * 0.32))),
            MeshMaterial3d(snow_mat.clone()),
            Transform::from_xyz(px, h * 0.94, pz),
        ));
        // Tiny snow peak
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(bw * 0.18, h * 0.06, bw * 0.14))),
            MeshMaterial3d(snow_mat.clone()),
            Transform::from_xyz(px, h * 1.01, pz),
        ));
    }
}

fn spawn_farm_walls(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    let wall_mat  = materials.add(flat(c(STONE_DARK.0, STONE_DARK.1, STONE_DARK.2)));
    let stone_mat = materials.add(flat(c(STONE_MID.0, STONE_MID.1, STONE_MID.2)));

    // North wall (z=2, along x=3..21)
    for x in 3..21i32 {
        if x == 11 { continue; } // gate opening
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(TILE, 0.65, 0.35))),
            MeshMaterial3d(wall_mat.clone()),
            Transform::from_xyz(x as f32 * TILE, 0.42, 2.0 * TILE - TILE * 0.5),
        ));
    }
    // South wall (z=21)
    for x in 3..21i32 {
        if x == 11 { continue; }
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(TILE, 0.65, 0.35))),
            MeshMaterial3d(wall_mat.clone()),
            Transform::from_xyz(x as f32 * TILE, 0.42, 21.0 * TILE + TILE * 0.5),
        ));
    }
    // West wall (x=2)
    for z in 3..21i32 {
        if z == 11 { continue; }
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.35, 0.65, TILE))),
            MeshMaterial3d(wall_mat.clone()),
            Transform::from_xyz(2.0 * TILE - TILE * 0.5, 0.42, z as f32 * TILE),
        ));
    }
    // East wall (x=21)
    for z in 3..21i32 {
        if z == 11 { continue; }
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.35, 0.65, TILE))),
            MeshMaterial3d(wall_mat.clone()),
            Transform::from_xyz(21.0 * TILE + TILE * 0.5, 0.42, z as f32 * TILE),
        ));
    }
    // Corner pillars (chunkier)
    for &(cx, cz) in &[(2i32,2i32),(21,2),(2,21),(21,21)] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.60, 1.10, 0.60))),
            MeshMaterial3d(stone_mat.clone()),
            Transform::from_xyz(cx as f32 * TILE, 0.65, cz as f32 * TILE),
        ));
    }
}

fn spawn_standing_stone(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    wx: f32, wz: f32, height: f32, lean: f32,
) {
    let mat = materials.add(flat(c(STONE_DARK.0, STONE_DARK.1, STONE_DARK.2)));
    let top = materials.add(flat(c(STONE_MID.0, STONE_MID.1, STONE_MID.2)));
    // Main stone
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.42, height, 0.28))),
        MeshMaterial3d(mat),
        Transform::from_xyz(wx, height * 0.5, wz)
            .with_rotation(Quat::from_rotation_z(lean)),
    ));
    // Worn flat top
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.52, 0.14, 0.36))),
        MeshMaterial3d(top),
        Transform::from_xyz(wx, height + 0.06, wz),
    ));
}

fn spawn_dark_tree(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    wx: f32, wz: f32,
) {
    let trunk = materials.add(flat(c(WOOD_DARK.0, WOOD_DARK.1, WOOD_DARK.2)));
    let leaf1 = materials.add(flat(c(LEAF_DARK.0, LEAF_DARK.1, LEAF_DARK.2)));
    let leaf2 = materials.add(flat(c(LEAF_MID.0,  LEAF_MID.1,  LEAF_MID.2)));

    // Gnarled trunk (slightly tilted)
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.28, 1.8, 0.28))),
        MeshMaterial3d(trunk),
        Transform::from_xyz(wx, 0.9, wz)
            .with_rotation(Quat::from_rotation_z(0.06)),
    ));
    // Lower canopy (wide and dark)
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(1.0).mesh().ico(1).unwrap())),
        MeshMaterial3d(leaf1),
        Transform::from_xyz(wx + 0.1, 2.4, wz),
    ));
    // Upper canopy (narrower, slightly lighter)
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(0.60).mesh().ico(1).unwrap())),
        MeshMaterial3d(leaf2),
        Transform::from_xyz(wx - 0.1, 3.1, wz),
    ));
}

fn spawn_ruin_arch(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    wx: f32, wz: f32,
) {
    let mat = materials.add(flat(c(STONE_DARK.0, STONE_DARK.1, STONE_DARK.2)));
    // Left pillar
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.45, 2.8, 0.45))),
        MeshMaterial3d(mat.clone()),
        Transform::from_xyz(wx - 0.8, 1.4, wz),
    ));
    // Right pillar (broken, shorter)
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.45, 1.8, 0.45))),
        MeshMaterial3d(mat.clone()),
        Transform::from_xyz(wx + 0.8, 0.9, wz),
    ));
    // Lintel (broken, tilted)
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.9, 0.35, 0.40))),
        MeshMaterial3d(mat.clone()),
        Transform::from_xyz(wx, 2.85, wz)
            .with_rotation(Quat::from_rotation_z(-0.15)),
    ));
    // Fallen block
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.70, 0.35, 0.45))),
        MeshMaterial3d(mat),
        Transform::from_xyz(wx + 1.4, 0.18, wz + 0.3)
            .with_rotation(Quat::from_rotation_z(0.3)),
    ));
}

fn spawn_crop(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    tx: i32, tz: i32, kind: CropKind, watered: bool,
) -> Entity {
    commands.spawn((
        CropComp { kind, timer: 0.0, watered, stage: 0, tx, tz },
        Transform::from_xyz(tx as f32 * TILE, 0.0, tz as f32 * TILE),
        Visibility::default(),
    )).with_children(|p| {
        // Stem
        p.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.11, 0.30, 0.11))),
            MeshMaterial3d(materials.add(flat(c(0.22, 0.50, 0.18)))),
            Transform::from_xyz(0.0, 0.17, 0.0),
        ));
        // Glowing bud
        p.spawn((
            Mesh3d(meshes.add(Sphere::new(0.16).mesh().ico(1).unwrap())),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: kind.color(),
                emissive: kind.emissive(),
                flat_shading: true,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.44, 0.0),
        ));
    }).id()
}

fn spawn_burst(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3, color: Color, count: u32,
) {
    let mesh = meshes.add(Sphere::new(0.09).mesh().ico(0).unwrap());
    let l = color.to_linear();
    let mat = materials.add(StandardMaterial {
        base_color: color,
        emissive: LinearRgba::new(l.red*0.8, l.green*0.8, l.blue*0.8, 1.0),
        ..default()
    });
    for i in 0..count {
        let a = i as f32 / count as f32 * std::f32::consts::TAU;
        let sp = 1.4 + (i as f32 * 0.35) % 1.0;
        commands.spawn((
            Particle { life: 0.65, vel: Vec3::new(a.cos()*sp, 2.8, a.sin()*sp) },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(pos),
        ));
    }
}

// ── Systems ───────────────────────────────────────────────────────────────────

fn player_system(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut world: ResMut<GameWorld>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pq: Query<(&mut Player, &mut Transform)>,
    mut cam_q: Query<&mut Transform, (With<Camera3d>, Without<Player>)>,
    mut crop_q: Query<(Entity, &mut CropComp)>,
) {
    let Ok((mut player, mut pt)) = pq.get_single_mut() else { return };
    let dt = time.delta_secs();
    player.cooldown -= dt;

    // Tool selection
    let tools = Tool::all();
    if keys.just_pressed(KeyCode::KeyQ) {
        player.tool_idx = (player.tool_idx + tools.len() - 1) % tools.len();
        player.tool = tools[player.tool_idx];
    }
    if keys.just_pressed(KeyCode::KeyZ) {
        player.tool_idx = (player.tool_idx + 1) % tools.len();
        player.tool = tools[player.tool_idx];
    }
    for (i, &k) in [
        KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3,
        KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6,
    ].iter().enumerate() {
        if keys.just_pressed(k) && i < tools.len() {
            player.tool_idx = i;
            player.tool = tools[i];
        }
    }

    // Movement
    let mut dir = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp)    { dir.z -= 1.0; }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown)  { dir.z += 1.0; }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft)  { dir.x -= 1.0; }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { dir.x += 1.0; }
    if dir.length_squared() > 0.0 {
        dir = dir.normalize();
        player.facing = dir;
        let next = pt.translation + dir * SPEED * dt;
        let ntx = (next.x / TILE).round() as i32;
        let ntz = (next.z / TILE).round() as i32;
        let ctx = (pt.translation.x / TILE).round() as i32;
        let ctz = (pt.translation.z / TILE).round() as i32;
        if world.walkable(ntx, ctz) { pt.translation.x = next.x; }
        if world.walkable(ctx, ntz) { pt.translation.z = next.z; }
        pt.translation.x = pt.translation.x.clamp(TILE, (MAP_W-2) as f32 * TILE);
        pt.translation.z = pt.translation.z.clamp(TILE, (MAP_H-2) as f32 * TILE);
        let angle = dir.z.atan2(dir.x);
        pt.rotation = Quat::from_rotation_y(-angle + std::f32::consts::FRAC_PI_2);
    }

    // Camera follow
    if let Ok(mut ct) = cam_q.get_single_mut() {
        let target = pt.translation + Vec3::new(16.0, 30.0, 20.0);
        ct.translation = ct.translation.lerp(target, 0.09);
        ct.look_at(pt.translation + Vec3::Y * 0.5, Vec3::Y);
    }

    // Use tool
    if (keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::KeyF))
        && player.cooldown <= 0.0
    {
        player.cooldown = 0.30;
        let tx = ((pt.translation.x + player.facing.x * TILE) / TILE).round() as i32;
        let tz = ((pt.translation.z + player.facing.z * TILE) / TILE).round() as i32;
        let tile = world.get(tx, tz);
        let crop_ent = world.idx(tx, tz).and_then(|i| world.crops[i]);
        let fx = tx as f32 * TILE;
        let fz = tz as f32 * TILE;

        match player.tool {
            Tool::Hoe => {
                if tile == Tile::Grass {
                    world.set(tx, tz, Tile::Soil);
                    spawn_burst(&mut commands, &mut meshes, &mut materials,
                        Vec3::new(fx, 0.4, fz), c(0.30, 0.20, 0.12), 5);
                }
            }
            Tool::Can => {
                if matches!(tile, Tile::Soil | Tile::WetSoil) {
                    world.set(tx, tz, Tile::WetSoil);
                    if let Some(ent) = crop_ent {
                        for (e, mut crop) in crop_q.iter_mut() {
                            if e == ent { crop.watered = true; }
                        }
                    }
                    spawn_burst(&mut commands, &mut meshes, &mut materials,
                        Vec3::new(fx, 0.4, fz), c(0.25, 0.50, 0.90), 7);
                }
            }
            Tool::Wheat | Tool::Herb | Tool::Shroom => {
                if matches!(tile, Tile::Soil | Tile::WetSoil) && crop_ent.is_none() {
                    let kind = match player.tool {
                        Tool::Wheat => CropKind::Wheat,
                        Tool::Herb  => CropKind::Herb,
                        _           => CropKind::Shroom,
                    };
                    let e = spawn_crop(&mut commands, &mut meshes, &mut materials,
                        tx, tz, kind, tile == Tile::WetSoil);
                    if let Some(i) = world.idx(tx, tz) { world.crops[i] = Some(e); }
                    spawn_burst(&mut commands, &mut meshes, &mut materials,
                        Vec3::new(fx, 0.4, fz), kind.color(), 4);
                }
            }
            Tool::Scythe => {
                if let Some(ent) = crop_ent {
                    for (e, crop) in crop_q.iter() {
                        if e == ent && crop.stage == 3 {
                            match crop.kind {
                                CropKind::Wheat => player.wheat  += 1,
                                CropKind::Herb  => player.herb   += 1,
                                CropKind::Shroom=> player.shroom += 1,
                            }
                            player.gold += 5;
                            spawn_burst(&mut commands, &mut meshes, &mut materials,
                                Vec3::new(fx, 0.6, fz), crop.kind.color(), 10);
                            commands.entity(e).despawn_recursive();
                            if let Some(i) = world.idx(tx, tz) {
                                world.crops[i] = None;
                                world.set(tx, tz, Tile::Soil);
                            }
                            break;
                        }
                    }
                }
            }
        }
    }
}

fn crop_system(
    time: Res<Time>,
    mut crop_q: Query<(&mut CropComp, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    for (mut crop, mut t) in crop_q.iter_mut() {
        if crop.watered && crop.stage < 3 {
            crop.timer += dt;
            crop.stage = ((crop.timer / GROW_SECS * 3.0).floor() as u8).min(3);
        }
        let s = 0.55 + crop.stage as f32 * 0.18;
        t.scale = Vec3::splat(s);
        let sway = (elapsed * 1.2 + t.translation.x * 0.6).sin() * 0.03;
        t.rotation = Quat::from_rotation_z(sway);
    }
}

fn day_night_system(
    time: Res<Time>,
    mut day: ResMut<DayState>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<SunMarker>>,
    mut ambient: ResMut<AmbientLight>,
    mut clear: ResMut<ClearColor>,
    mut world: ResMut<GameWorld>,
    mut crop_q: Query<&mut CropComp>,
) {
    day.tick(time.delta_secs());

    if day.new_day {
        for tile in world.tiles.iter_mut() {
            if *tile == Tile::WetSoil { *tile = Tile::Soil; }
        }
        for mut crop in crop_q.iter_mut() { crop.watered = false; }
    }

    let (bright, sky) = day.atmosphere();
    let sky_lin = sky.to_linear();
    clear.0 = Color::LinearRgba(sky_lin);
    ambient.brightness = bright * 220.0;
    ambient.color = day.sun_color();

    if let Ok((mut sun, mut st)) = sun_q.get_single_mut() {
        let a = day.tod * std::f32::consts::PI;
        st.rotation = Quat::from_euler(EulerRot::XYZ, -0.5 - a.sin()*0.7, 0.6, 0.0);
        sun.illuminance = (bright * 14_000.0).max(60.0);
        sun.color = day.sun_color();
    }
}

fn particle_system(
    time: Res<Time>,
    mut commands: Commands,
    mut pq: Query<(Entity, &mut Particle, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (e, mut p, mut t) in pq.iter_mut() {
        p.life -= dt;
        if p.life <= 0.0 { commands.entity(e).despawn(); continue; }
        p.vel.y -= 6.0 * dt;
        t.translation += p.vel * dt;
        t.scale = Vec3::splat((p.life * 1.6).min(1.0));
    }
}

fn hud_system(
    player_q: Query<&Player>,
    day: Res<DayState>,
    mut day_q:  Query<&mut Text, (With<HudDay>,  Without<HudTool>, Without<HudInv>)>,
    mut tool_q: Query<&mut Text, (With<HudTool>, Without<HudDay>,  Without<HudInv>)>,
    mut inv_q:  Query<&mut Text, (With<HudInv>,  Without<HudDay>,  Without<HudTool>)>,
) {
    let Ok(player) = player_q.get_single() else { return };
    let hour = (day.tod * 24.0) as u32;
    let h12  = if hour % 12 == 0 { 12 } else { hour % 12 };
    let ampm = if hour < 12 { "AM" } else { "PM" };
    let icon = if day.is_night() { "☽" } else { "✦" };

    if let Ok(mut t) = day_q.get_single_mut() {
        **t = format!("{} Day {}   {:2}:00 {}", icon, day.day, h12, ampm);
    }
    if let Ok(mut t) = tool_q.get_single_mut() {
        **t = format!("[ {} ]", player.tool.name());
    }
    if let Ok(mut t) = inv_q.get_single_mut() {
        **t = format!(
            "Wheat {}  Herb {}  Shroom {}  Gold {}",
            player.wheat, player.herb, player.shroom, player.gold
        );
    }
}
