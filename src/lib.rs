use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet, VecDeque};
use std::fmt;

#[derive(Debug)]
pub enum BoustroError {
    Json(serde_json::Error),
    InvalidRoom(String),
}

impl fmt::Display for BoustroError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BoustroError::Json(e) => write!(f, "JSON parse error: {e}"),
            BoustroError::InvalidRoom(msg) => write!(f, "invalid room: {msg}"),
        }
    }
}

impl std::error::Error for BoustroError {}

impl From<serde_json::Error> for BoustroError {
    fn from(value: serde_json::Error) -> Self {
        BoustroError::Json(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Point {
    pub x: usize,
    pub y: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

impl Rect {
    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.x < self.x + self.w && p.y >= self.y && p.y < self.y + self.h
    }

    pub fn cells(&self) -> impl Iterator<Item = Point> + '_ {
        (self.y..self.y + self.h)
            .flat_map(move |y| (self.x..self.x + self.w).map(move |x| Point { x, y }))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Obstacle {
    pub id: String,
    #[serde(default = "default_obstacle_kind")]
    pub kind: String,
    pub rect: Rect,
    #[serde(default)]
    pub movable: bool,
    #[serde(default)]
    pub under_edge: bool,
    #[serde(default)]
    pub move_cost: u32,
}

fn default_obstacle_kind() -> String {
    "furniture".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SoilKind {
    Crumbs,
    Dust,
    PetHair,
    WetSpill,
    Laundry,
    Dishes,
    Toys,
    Papers,
    Trash,
    BathroomGrime,
    ContactSoil,
    Unknown,
}

impl Default for SoilKind {
    fn default() -> Self {
        SoilKind::Unknown
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoilZone {
    pub id: String,
    #[serde(default)]
    pub kind: SoilKind,
    #[serde(default = "default_severity")]
    pub severity: u8,
    #[serde(default)]
    pub contamination: bool,
    #[serde(default)]
    pub height_layer: u8,
    pub rect: Rect,
}

fn default_severity() -> u8 {
    3
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum TaskMode {
    Pickup,
    Sort,
    Dust,
    Wipe,
    Sweep,
    Vacuum,
    Mop,
    Disinfect,
    Laundry,
    Trash,
    Reset,
    Inspect,
}

impl TaskMode {
    pub fn is_wet(self) -> bool {
        matches!(self, TaskMode::Mop | TaskMode::Wipe | TaskMode::Disinfect)
    }
    pub fn is_floor(self) -> bool {
        matches!(
            self,
            TaskMode::Sweep | TaskMode::Vacuum | TaskMode::Mop | TaskMode::Inspect
        )
    }
    pub fn order_rank(self) -> u8 {
        match self {
            TaskMode::Pickup | TaskMode::Trash | TaskMode::Laundry | TaskMode::Sort => 0,
            TaskMode::Dust => 1,
            TaskMode::Reset => 2,
            TaskMode::Wipe => 3,
            TaskMode::Disinfect => 4,
            TaskMode::Sweep | TaskMode::Vacuum => 5,
            TaskMode::Mop => 6,
            TaskMode::Inspect => 7,
        }
    }
    pub fn tool(self) -> &'static str {
        match self {
            TaskMode::Pickup | TaskMode::Sort | TaskMode::Reset => "hands + bin",
            TaskMode::Dust => "duster",
            TaskMode::Wipe => "cloth",
            TaskMode::Sweep => "broom",
            TaskMode::Vacuum => "vacuum",
            TaskMode::Mop => "mop",
            TaskMode::Disinfect => "disinfectant cloth",
            TaskMode::Laundry => "hamper",
            TaskMode::Trash => "trash bag",
            TaskMode::Inspect => "flashlight/checklist",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Constraints {
    #[serde(default)]
    pub time_box_minutes: Option<u32>,
    #[serde(default)]
    pub energy_budget: Option<u32>,
    #[serde(default)]
    pub avoid_bending: bool,
    #[serde(default)]
    pub no_heavy_lift: bool,
    #[serde(default = "default_true")]
    pub keep_exit_clear: bool,
    #[serde(default)]
    pub low_noise: bool,
}

impl Default for Constraints {
    fn default() -> Self {
        Self {
            time_box_minutes: None,
            energy_budget: None,
            avoid_bending: false,
            no_heavy_lift: false,
            keep_exit_clear: true,
            low_noise: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StagingPoint {
    pub id: String,
    #[serde(default = "default_stage_kind")]
    pub kind: String,
    pub position: Point,
    #[serde(default = "default_capacity")]
    pub capacity: u8,
}

fn default_stage_kind() -> String {
    "supplies".to_string()
}
fn default_capacity() -> u8 {
    3
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomInput {
    pub name: String,
    #[serde(default = "default_room_type")]
    pub room_type: String,
    pub width: usize,
    pub height: usize,
    #[serde(default)]
    pub entrance: Option<Point>,
    #[serde(default)]
    pub exit: Option<Point>,
    #[serde(default)]
    pub obstacles: Vec<Obstacle>,
    #[serde(default)]
    pub soil_zones: Vec<SoilZone>,
    #[serde(default)]
    pub tasks: Vec<TaskMode>,
    #[serde(default)]
    pub staging_points: Vec<StagingPoint>,
    #[serde(default)]
    pub constraints: Constraints,
}

fn default_room_type() -> String {
    "room".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageCell {
    pub id: String,
    pub row: usize,
    pub start: Point,
    pub end: Point,
    pub length: usize,
    pub lane_orientation: String,
    pub soil_score: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteStep {
    pub order: usize,
    pub task: TaskMode,
    pub action: String,
    pub tool: String,
    pub start: Option<Point>,
    pub end: Option<Point>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeadZone {
    pub point: Point,
    pub reason: String,
    pub severity: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteScore {
    pub coverage_percent: f32,
    pub turns: u32,
    pub backtracking_steps: u32,
    pub wet_barrier_crossings: u32,
    pub fatigue_score: u32,
    pub estimated_minutes: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartialPlan {
    pub label: String,
    pub minutes: u32,
    pub covered_cells: usize,
    pub stop_boundary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteReport {
    pub room: String,
    pub lane_orientation: String,
    pub route: Vec<Point>,
    pub cells: Vec<CoverageCell>,
    pub missed_cells: Vec<Point>,
    pub dead_zones: Vec<DeadZone>,
    pub steps: Vec<RouteStep>,
    pub staging_recommendations: Vec<String>,
    pub score: RouteScore,
    pub partial_plans: Vec<PartialPlan>,
    pub ascii_map: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    Open,
    Blocked,
}

pub fn parse_room(json: &str) -> Result<RoomInput, BoustroError> {
    let room: RoomInput = serde_json::from_str(json)?;
    validate_room(&room)?;
    Ok(room)
}

pub fn sample_room_json() -> String {
    let sample = RoomInput {
        name: "Sample kitchen".to_string(),
        room_type: "kitchen".to_string(),
        width: 12,
        height: 8,
        entrance: Some(Point { x: 0, y: 7 }),
        exit: Some(Point { x: 0, y: 7 }),
        obstacles: vec![
            Obstacle {
                id: "island".to_string(),
                kind: "counter".to_string(),
                rect: Rect {
                    x: 4,
                    y: 2,
                    w: 3,
                    h: 2,
                },
                movable: false,
                under_edge: false,
                move_cost: 0,
            },
            Obstacle {
                id: "table".to_string(),
                kind: "table".to_string(),
                rect: Rect {
                    x: 8,
                    y: 4,
                    w: 2,
                    h: 2,
                },
                movable: true,
                under_edge: true,
                move_cost: 3,
            },
        ],
        soil_zones: vec![
            SoilZone {
                id: "crumbs".to_string(),
                kind: SoilKind::Crumbs,
                severity: 5,
                contamination: false,
                height_layer: 0,
                rect: Rect {
                    x: 1,
                    y: 5,
                    w: 4,
                    h: 2,
                },
            },
            SoilZone {
                id: "spill".to_string(),
                kind: SoilKind::WetSpill,
                severity: 4,
                contamination: false,
                height_layer: 0,
                rect: Rect {
                    x: 9,
                    y: 1,
                    w: 2,
                    h: 1,
                },
            },
            SoilZone {
                id: "counter_touch".to_string(),
                kind: SoilKind::ContactSoil,
                severity: 3,
                contamination: true,
                height_layer: 2,
                rect: Rect {
                    x: 0,
                    y: 0,
                    w: 3,
                    h: 1,
                },
            },
        ],
        tasks: vec![
            TaskMode::Trash,
            TaskMode::Wipe,
            TaskMode::Sweep,
            TaskMode::Mop,
            TaskMode::Inspect,
        ],
        staging_points: vec![StagingPoint {
            id: "door".to_string(),
            kind: "trash+supplies".to_string(),
            position: Point { x: 0, y: 7 },
            capacity: 4,
        }],
        constraints: Constraints {
            time_box_minutes: Some(15),
            energy_budget: Some(7),
            avoid_bending: false,
            no_heavy_lift: true,
            keep_exit_clear: true,
            low_noise: false,
        },
    };
    serde_json::to_string_pretty(&sample).expect("sample serializes")
}

pub fn plan_room(room: &RoomInput) -> Result<RouteReport, BoustroError> {
    validate_room(room)?;
    let grid = build_grid(room);
    let walkable = walkable_cells(room, &grid);
    let orientation = choose_orientation(room);
    let route = boustrophedon_route(room, &grid, &orientation);
    let cells = decompose_cells(room, &grid, &orientation);
    let covered: HashSet<Point> = route.iter().copied().collect();
    let missed_cells = walkable
        .iter()
        .filter(|p| !covered.contains(p))
        .copied()
        .collect::<Vec<_>>();
    let dead_zones = detect_dead_zones(room, &grid);
    let steps = sequence_steps(room, &route, &cells, &dead_zones);
    let staging_recommendations = staging_plan(room, &grid);
    let score = score_route(room, &route, &walkable, &dead_zones, &steps);
    let partial_plans = partial_plans(&cells, &score, room.constraints.time_box_minutes);
    let ascii_map = render_ascii_map(room, &route, &dead_zones);
    Ok(RouteReport {
        room: room.name.clone(),
        lane_orientation: orientation,
        route,
        cells,
        missed_cells,
        dead_zones,
        steps,
        staging_recommendations,
        score,
        partial_plans,
        ascii_map,
    })
}

pub fn render_route_card(report: &RouteReport) -> String {
    let mut out = String::new();
    out.push_str(&format!("Boustro route card: {}\n", report.room));
    out.push_str(&format!("Coverage: {:.1}% | turns: {} | backtracks: {} | wet crossings: {} | fatigue: {} | est: {} min\n",
        report.score.coverage_percent, report.score.turns, report.score.backtracking_steps, report.score.wet_barrier_crossings, report.score.fatigue_score, report.score.estimated_minutes));
    out.push_str(&format!(
        "Lane orientation: {}\n\n",
        report.lane_orientation
    ));
    out.push_str("Staging:\n");
    for rec in &report.staging_recommendations {
        out.push_str(&format!("- {rec}\n"));
    }
    out.push_str("\nSteps:\n");
    for step in &report.steps {
        let span = match (step.start, step.end) {
            (Some(a), Some(b)) => format!(" ({},{}) -> ({},{})", a.x, a.y, b.x, b.y),
            _ => String::new(),
        };
        let warns = if step.warnings.is_empty() {
            String::new()
        } else {
            format!(" Warning: {}", step.warnings.join("; "))
        };
        out.push_str(&format!(
            "{}. {:?}: {} [{}]{}{}\n",
            step.order, step.task, step.action, step.tool, span, warns
        ));
    }
    out.push_str("\nDead-zone checklist:\n");
    if report.dead_zones.is_empty() {
        out.push_str("- No major dead zones detected.\n");
    } else {
        for dz in &report.dead_zones {
            out.push_str(&format!(
                "- ({},{}): {} (severity {})\n",
                dz.point.x, dz.point.y, dz.reason, dz.severity
            ));
        }
    }
    out.push_str("\nPartial/time-box options:\n");
    for plan in &report.partial_plans {
        out.push_str(&format!(
            "- {}: {} min, {} lane cells, stop at {}\n",
            plan.label, plan.minutes, plan.covered_cells, plan.stop_boundary
        ));
    }
    out.push_str("\nASCII map (# obstacle, * route, ! dead zone, s soil, E exit):\n");
    out.push_str(&report.ascii_map);
    out
}

pub fn report_json(report: &RouteReport) -> String {
    serde_json::to_string_pretty(report).expect("report serializes")
}

fn validate_room(room: &RoomInput) -> Result<(), BoustroError> {
    if room.width == 0 || room.height == 0 {
        return Err(BoustroError::InvalidRoom(
            "width and height must be positive".to_string(),
        ));
    }
    if room.width > 200 || room.height > 200 {
        return Err(BoustroError::InvalidRoom(
            "room grid is too large; max 200x200".to_string(),
        ));
    }
    for p in room.entrance.iter().chain(room.exit.iter()) {
        if p.x >= room.width || p.y >= room.height {
            return Err(BoustroError::InvalidRoom(
                "entrance/exit outside room".to_string(),
            ));
        }
    }
    for obs in &room.obstacles {
        validate_rect(room, &obs.rect, &format!("obstacle {}", obs.id))?;
    }
    for soil in &room.soil_zones {
        validate_rect(room, &soil.rect, &format!("soil zone {}", soil.id))?;
    }
    Ok(())
}

fn validate_rect(room: &RoomInput, rect: &Rect, label: &str) -> Result<(), BoustroError> {
    if rect.w == 0 || rect.h == 0 || rect.x + rect.w > room.width || rect.y + rect.h > room.height {
        return Err(BoustroError::InvalidRoom(format!(
            "{label} rectangle outside room or empty"
        )));
    }
    Ok(())
}

fn build_grid(room: &RoomInput) -> Vec<Vec<Mark>> {
    let mut grid = vec![vec![Mark::Open; room.width]; room.height];
    for obs in &room.obstacles {
        for p in obs.rect.cells() {
            grid[p.y][p.x] = Mark::Blocked;
        }
    }
    grid
}

fn walkable_cells(room: &RoomInput, grid: &[Vec<Mark>]) -> Vec<Point> {
    (0..room.height)
        .flat_map(|y| (0..room.width).map(move |x| Point { x, y }))
        .filter(|p| grid[p.y][p.x] == Mark::Open)
        .collect()
}

fn choose_orientation(room: &RoomInput) -> String {
    let obstacle_density = room
        .obstacles
        .iter()
        .map(|o| o.rect.w * o.rect.h)
        .sum::<usize>() as f32
        / (room.width * room.height) as f32;
    if room.height > room.width || obstacle_density > 0.28 {
        "vertical".to_string()
    } else {
        "horizontal".to_string()
    }
}

fn boustrophedon_route(room: &RoomInput, grid: &[Vec<Mark>], orientation: &str) -> Vec<Point> {
    let mut route = Vec::new();
    if orientation == "vertical" {
        for x in 0..room.width {
            let ys: Box<dyn Iterator<Item = usize>> = if x % 2 == 0 {
                Box::new(0..room.height)
            } else {
                Box::new((0..room.height).rev())
            };
            for y in ys {
                if grid[y][x] == Mark::Open {
                    route.push(Point { x, y });
                }
            }
        }
    } else {
        for y in 0..room.height {
            let xs: Box<dyn Iterator<Item = usize>> = if y % 2 == 0 {
                Box::new(0..room.width)
            } else {
                Box::new((0..room.width).rev())
            };
            for x in xs {
                if grid[y][x] == Mark::Open {
                    route.push(Point { x, y });
                }
            }
        }
    }
    if let Some(exit) = room.exit {
        if let Some(pos) = route.iter().position(|p| *p == exit) {
            route.rotate_left(pos);
        }
    } else if let Some(entrance) = room.entrance {
        if let Some(pos) = route.iter().position(|p| *p == entrance) {
            route.rotate_left(pos);
        }
    }
    route
}

fn decompose_cells(room: &RoomInput, grid: &[Vec<Mark>], orientation: &str) -> Vec<CoverageCell> {
    let mut cells = Vec::new();
    if orientation == "vertical" {
        for x in 0..room.width {
            let mut y = 0;
            while y < room.height {
                while y < room.height && grid[y][x] == Mark::Blocked {
                    y += 1;
                }
                if y >= room.height {
                    break;
                }
                let start_y = y;
                while y < room.height && grid[y][x] == Mark::Open {
                    y += 1;
                }
                let start = Point { x, y: start_y };
                let end = Point { x, y: y - 1 };
                cells.push(CoverageCell {
                    id: format!("C{}", cells.len() + 1),
                    row: x,
                    start,
                    end,
                    length: y - start_y,
                    lane_orientation: orientation.to_string(),
                    soil_score: soil_score_for_span(room, start, end),
                });
            }
        }
    } else {
        for y in 0..room.height {
            let mut x = 0;
            while x < room.width {
                while x < room.width && grid[y][x] == Mark::Blocked {
                    x += 1;
                }
                if x >= room.width {
                    break;
                }
                let start_x = x;
                while x < room.width && grid[y][x] == Mark::Open {
                    x += 1;
                }
                let start = Point { x: start_x, y };
                let end = Point { x: x - 1, y };
                cells.push(CoverageCell {
                    id: format!("C{}", cells.len() + 1),
                    row: y,
                    start,
                    end,
                    length: x - start_x,
                    lane_orientation: orientation.to_string(),
                    soil_score: soil_score_for_span(room, start, end),
                });
            }
        }
    }
    cells.sort_by_key(|c| (std::cmp::Reverse(c.soil_score), c.row, c.start.x, c.start.y));
    cells
}

fn soil_score_for_span(room: &RoomInput, start: Point, end: Point) -> u32 {
    let mut score = 0;
    let min_x = start.x.min(end.x);
    let max_x = start.x.max(end.x);
    let min_y = start.y.min(end.y);
    let max_y = start.y.max(end.y);
    for soil in &room.soil_zones {
        for p in soil.rect.cells() {
            if p.x >= min_x && p.x <= max_x && p.y >= min_y && p.y <= max_y {
                score += soil.severity as u32 + if soil.contamination { 2 } else { 0 };
            }
        }
    }
    score
}

fn detect_dead_zones(room: &RoomInput, grid: &[Vec<Mark>]) -> Vec<DeadZone> {
    let mut zones: BTreeMap<PointKey, DeadZone> = BTreeMap::new();
    for corner in [
        Point { x: 0, y: 0 },
        Point {
            x: room.width - 1,
            y: 0,
        },
        Point {
            x: 0,
            y: room.height - 1,
        },
        Point {
            x: room.width - 1,
            y: room.height - 1,
        },
    ] {
        if grid[corner.y][corner.x] == Mark::Open {
            zones.insert(
                PointKey::from(corner),
                DeadZone {
                    point: corner,
                    reason: "corner edge check".to_string(),
                    severity: 2,
                },
            );
        }
    }
    if let Some(entrance) = room.entrance {
        for p in neighbors4(entrance, room.width, room.height) {
            if grid[p.y][p.x] == Mark::Open {
                zones.insert(
                    PointKey::from(p),
                    DeadZone {
                        point: p,
                        reason: "behind-door/threshold arc".to_string(),
                        severity: 3,
                    },
                );
            }
        }
    }
    for obs in &room.obstacles {
        let severity = if obs.under_edge || obs.kind.contains("bed") || obs.kind.contains("table") {
            4
        } else {
            3
        };
        let reason = if obs.under_edge {
            format!("under-edge around {}", obs.id)
        } else {
            format!("base edge around {}", obs.id)
        };
        let min_x = obs.rect.x.saturating_sub(1);
        let max_x = (obs.rect.x + obs.rect.w).min(room.width - 1);
        let min_y = obs.rect.y.saturating_sub(1);
        let max_y = (obs.rect.y + obs.rect.h).min(room.height - 1);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let p = Point { x, y };
                if !obs.rect.contains(p) && grid[y][x] == Mark::Open {
                    zones.entry(PointKey::from(p)).or_insert(DeadZone {
                        point: p,
                        reason: reason.clone(),
                        severity,
                    });
                }
            }
        }
    }
    zones.into_values().collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct PointKey(usize, usize);
impl From<Point> for PointKey {
    fn from(p: Point) -> Self {
        Self(p.y, p.x)
    }
}

fn neighbors4(p: Point, width: usize, height: usize) -> Vec<Point> {
    let mut out = Vec::new();
    if p.x > 0 {
        out.push(Point { x: p.x - 1, y: p.y });
    }
    if p.y > 0 {
        out.push(Point { x: p.x, y: p.y - 1 });
    }
    if p.x + 1 < width {
        out.push(Point { x: p.x + 1, y: p.y });
    }
    if p.y + 1 < height {
        out.push(Point { x: p.x, y: p.y + 1 });
    }
    out
}

fn sequence_steps(
    room: &RoomInput,
    route: &[Point],
    cells: &[CoverageCell],
    dead_zones: &[DeadZone],
) -> Vec<RouteStep> {
    let mut tasks = if room.tasks.is_empty() {
        vec![
            TaskMode::Pickup,
            TaskMode::Dust,
            TaskMode::Sweep,
            TaskMode::Mop,
            TaskMode::Inspect,
        ]
    } else {
        room.tasks.clone()
    };
    tasks.sort_by_key(|t| t.order_rank());
    tasks.dedup();
    if room.constraints.low_noise {
        tasks.retain(|t| *t != TaskMode::Vacuum);
        if !tasks.contains(&TaskMode::Sweep) {
            tasks.push(TaskMode::Sweep);
        }
        tasks.sort_by_key(|t| t.order_rank());
    }
    let mut steps = Vec::new();
    for task in tasks {
        let mut warnings = Vec::new();
        if task == TaskMode::Mop
            && !steps
                .iter()
                .any(|s: &RouteStep| matches!(s.task, TaskMode::Sweep | TaskMode::Vacuum))
        {
            warnings.push(
                "mop should follow dry crumb pickup; inserted sequencing reminder".to_string(),
            );
        }
        if task == TaskMode::Disinfect && room.room_type.contains("bath") {
            warnings.push(
                "bathroom/contact contamination: keep this after general clean zones".to_string(),
            );
        }
        if room.constraints.avoid_bending
            && matches!(task, TaskMode::Pickup | TaskMode::Laundry | TaskMode::Trash)
        {
            warnings.push("avoid bending: use grabber or skip floor-level items".to_string());
        }
        let (start, end) = if task.is_floor() {
            (route.first().copied(), route.last().copied())
        } else {
            (None, None)
        };
        let action = match task {
            TaskMode::Pickup => "collect loose objects before lanes".to_string(),
            TaskMode::Sort => "sort clutter into keep/trash/relocate bins".to_string(),
            TaskMode::Dust => "work high-to-low along perimeter and obstacle tops".to_string(),
            TaskMode::Wipe => "wipe food/contact surfaces before floor work".to_string(),
            TaskMode::Sweep => format!(
                "dry boustrophedon pass across {} coverage lanes",
                cells.len()
            ),
            TaskMode::Vacuum => format!("vacuum with overlap margin across {} lanes", cells.len()),
            TaskMode::Mop => "wet pass backward toward exit; do not cross fresh lanes".to_string(),
            TaskMode::Disinfect => "disinfect contact points after wiping visible soil".to_string(),
            TaskMode::Laundry => "gather laundry toward hamper staging point".to_string(),
            TaskMode::Trash => "bag trash and stage near exit without blocking it".to_string(),
            TaskMode::Reset => "reset surfaces from clean side toward dirty side".to_string(),
            TaskMode::Inspect => format!("inspect {} flagged dead-zone points", dead_zones.len()),
        };
        steps.push(RouteStep {
            order: steps.len() + 1,
            task,
            action,
            tool: task.tool().to_string(),
            start,
            end,
            warnings,
        });
    }
    steps
}

fn staging_plan(room: &RoomInput, grid: &[Vec<Mark>]) -> Vec<String> {
    let mut recs = Vec::new();
    if room.staging_points.is_empty() {
        if let Some(exit) = room.exit.or(room.entrance) {
            recs.push(format!("Stage trash, hamper, and supplies one cell inside exit at ({},{}), keeping threshold clear.", exit.x, exit.y));
        } else {
            recs.push(
                "Stage supplies at the least dirty room edge; keep one exit lane open.".to_string(),
            );
        }
    } else {
        for sp in &room.staging_points {
            let mut note = format!(
                "Use '{}' ({}) at ({},{}) capacity {}.",
                sp.id, sp.kind, sp.position.x, sp.position.y, sp.capacity
            );
            if Some(sp.position) == room.exit && room.constraints.keep_exit_clear {
                note.push_str(" Shift half a cell inward so it does not block exit.");
            }
            if grid[sp.position.y][sp.position.x] == Mark::Blocked {
                note.push_str(" Warning: selected staging point is blocked by obstacle.");
            }
            recs.push(note);
        }
    }
    if room.tasks.iter().any(|t| t.is_wet()) {
        recs.push(
            "Keep mop bucket on dry side and finish wet lanes by backing out toward exit."
                .to_string(),
        );
    }
    if room.constraints.no_heavy_lift {
        recs.push(
            "No-heavy-lift: route around furniture; only move lightweight chairs/bins.".to_string(),
        );
    }
    recs
}

fn score_route(
    room: &RoomInput,
    route: &[Point],
    walkable: &[Point],
    dead_zones: &[DeadZone],
    steps: &[RouteStep],
) -> RouteScore {
    let covered: HashSet<Point> = route.iter().copied().collect();
    let coverage_percent = if walkable.is_empty() {
        0.0
    } else {
        (covered.len() as f32 / walkable.len() as f32) * 100.0
    };
    let mut turns = 0;
    let mut backtracking = 0;
    let mut seen = HashSet::new();
    let mut prev_dir: Option<(isize, isize)> = None;
    for win in route.windows(2) {
        if !seen.insert(win[0]) {
            backtracking += 1;
        }
        let dir = (
            win[1].x as isize - win[0].x as isize,
            win[1].y as isize - win[0].y as isize,
        );
        if let Some(pd) = prev_dir {
            if pd != dir {
                turns += 1;
            }
        }
        prev_dir = Some(dir);
    }
    let wet_points: HashSet<Point> = room
        .soil_zones
        .iter()
        .filter(|s| s.kind == SoilKind::WetSpill)
        .flat_map(|s| s.rect.cells())
        .collect();
    let wet_barrier_crossings = route
        .windows(2)
        .filter(|w| wet_points.contains(&w[0]) || wet_points.contains(&w[1]))
        .count() as u32;
    let tool_switches = steps.len().saturating_sub(1) as u32;
    let obstacle_fatigue: u32 = room
        .obstacles
        .iter()
        .map(|o| if o.movable { o.move_cost } else { 1 })
        .sum();
    let bend_penalty = if room.constraints.avoid_bending {
        dead_zones.len() as u32
    } else {
        dead_zones.iter().filter(|d| d.severity >= 4).count() as u32
    };
    let fatigue_score =
        turns / 3 + backtracking * 2 + tool_switches + obstacle_fatigue + bend_penalty;
    let estimated_minutes = ((route.len() as f32 / 18.0).ceil() as u32
        + tool_switches * 2
        + dead_zones.len() as u32 / 6)
        .max(1);
    RouteScore {
        coverage_percent,
        turns,
        backtracking_steps: backtracking,
        wet_barrier_crossings,
        fatigue_score,
        estimated_minutes,
    }
}

fn partial_plans(
    cells: &[CoverageCell],
    score: &RouteScore,
    requested: Option<u32>,
) -> Vec<PartialPlan> {
    let mut options = vec![5, 15, score.estimated_minutes.max(20)];
    if let Some(t) = requested {
        options.push(t);
    }
    options.sort_unstable();
    options.dedup();
    options
        .into_iter()
        .map(|minutes| {
            let ratio = (minutes as f32 / score.estimated_minutes.max(1) as f32).min(1.0);
            let covered = ((cells.len() as f32 * ratio).ceil() as usize)
                .min(cells.len())
                .max(1.min(cells.len()));
            let stop_boundary = cells
                .get(covered.saturating_sub(1))
                .map(|c| format!("{} ending at ({},{})", c.id, c.end.x, c.end.y))
                .unwrap_or_else(|| "no walkable lane".to_string());
            let label = if ratio >= 1.0 {
                "full coverage"
            } else if minutes <= 5 {
                "visible reset"
            } else {
                "high-impact partial"
            }
            .to_string();
            PartialPlan {
                label,
                minutes,
                covered_cells: covered,
                stop_boundary,
            }
        })
        .collect()
}

pub fn render_ascii_map(room: &RoomInput, route: &[Point], dead_zones: &[DeadZone]) -> String {
    let mut chars = vec![vec!['.'; room.width]; room.height];
    for obs in &room.obstacles {
        for p in obs.rect.cells() {
            chars[p.y][p.x] = '#';
        }
    }
    for soil in &room.soil_zones {
        for p in soil.rect.cells() {
            if chars[p.y][p.x] == '.' {
                chars[p.y][p.x] = 's';
            }
        }
    }
    for p in route {
        if chars[p.y][p.x] == '.' || chars[p.y][p.x] == 's' {
            chars[p.y][p.x] = '*';
        }
    }
    for dz in dead_zones {
        if chars[dz.point.y][dz.point.x] != '#' {
            chars[dz.point.y][dz.point.x] = '!';
        }
    }
    if let Some(e) = room.exit.or(room.entrance) {
        chars[e.y][e.x] = 'E';
    }
    let mut out = String::new();
    for row in chars {
        out.push_str(&row.into_iter().collect::<String>());
        out.push('\n');
    }
    out
}

pub fn connected_components(room: &RoomInput) -> Result<usize, BoustroError> {
    validate_room(room)?;
    let grid = build_grid(room);
    let mut remaining: HashSet<Point> = walkable_cells(room, &grid).into_iter().collect();
    let mut count = 0;
    while let Some(&start) = remaining.iter().next() {
        count += 1;
        let mut q = VecDeque::new();
        q.push_back(start);
        remaining.remove(&start);
        while let Some(p) = q.pop_front() {
            for n in neighbors4(p, room.width, room.height) {
                if grid[n.y][n.x] == Mark::Open && remaining.remove(&n) {
                    q.push_back(n);
                }
            }
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room() -> RoomInput {
        parse_room(r#"{
            "name":"unit room","room_type":"kitchen","width":6,"height":4,
            "entrance":{"x":0,"y":3},"exit":{"x":0,"y":3},
            "obstacles":[{"id":"table","kind":"table","rect":{"x":2,"y":1,"w":2,"h":1},"under_edge":true,"movable":true,"move_cost":2}],
            "soil_zones":[{"id":"crumbs","kind":"crumbs","severity":5,"rect":{"x":0,"y":2,"w":2,"h":1}},{"id":"spill","kind":"wet_spill","severity":3,"rect":{"x":5,"y":0,"w":1,"h":1}}],
            "tasks":["mop","sweep","wipe","trash","inspect"],
            "constraints":{"time_box_minutes":10,"no_heavy_lift":true}
        }"#).unwrap()
    }

    #[test]
    fn parses_sample_json() {
        let parsed = parse_room(&sample_room_json()).unwrap();
        assert_eq!(parsed.name, "Sample kitchen");
        assert!(parsed.tasks.contains(&TaskMode::Mop));
    }

    #[test]
    fn rejects_zero_size_room() {
        let err = parse_room(r#"{"name":"bad","width":0,"height":2}"#)
            .unwrap_err()
            .to_string();
        assert!(err.contains("width and height"));
    }

    #[test]
    fn rejects_rect_outside_room() {
        let err = parse_room(r#"{"name":"bad","width":2,"height":2,"obstacles":[{"id":"x","rect":{"x":1,"y":1,"w":3,"h":1}}]}"#).unwrap_err().to_string();
        assert!(err.contains("outside"));
    }

    #[test]
    fn route_covers_all_walkable_cells() {
        let report = plan_room(&room()).unwrap();
        assert!(report.missed_cells.is_empty());
        assert_eq!(report.score.coverage_percent, 100.0);
    }

    #[test]
    fn obstacle_splits_lanes_into_cells() {
        let report = plan_room(&room()).unwrap();
        assert!(report.cells.len() > 4);
        assert!(report.cells.iter().any(|c| c.length < 6));
    }

    #[test]
    fn dead_zones_include_under_edges_and_door_arc() {
        let report = plan_room(&room()).unwrap();
        assert!(report
            .dead_zones
            .iter()
            .any(|d| d.reason.contains("under-edge")));
        assert!(report.dead_zones.iter().any(|d| d.reason.contains("door")));
    }

    #[test]
    fn tasks_are_dry_before_wet() {
        let report = plan_room(&room()).unwrap();
        let sweep = report
            .steps
            .iter()
            .position(|s| s.task == TaskMode::Sweep)
            .unwrap();
        let mop = report
            .steps
            .iter()
            .position(|s| s.task == TaskMode::Mop)
            .unwrap();
        assert!(sweep < mop);
    }

    #[test]
    fn low_noise_replaces_vacuum_with_sweep() {
        let mut r = room();
        r.tasks = vec![TaskMode::Vacuum, TaskMode::Mop];
        r.constraints.low_noise = true;
        let report = plan_room(&r).unwrap();
        assert!(!report.steps.iter().any(|s| s.task == TaskMode::Vacuum));
        assert!(report.steps.iter().any(|s| s.task == TaskMode::Sweep));
    }

    #[test]
    fn staging_warns_when_exit_blocked_by_stage() {
        let mut r = room();
        r.staging_points = vec![StagingPoint {
            id: "exit".to_string(),
            kind: "trash".to_string(),
            position: Point { x: 0, y: 3 },
            capacity: 1,
        }];
        let report = plan_room(&r).unwrap();
        assert!(report
            .staging_recommendations
            .join(" ")
            .contains("does not block exit"));
    }

    #[test]
    fn ascii_map_contains_expected_symbols() {
        let report = plan_room(&room()).unwrap();
        assert!(report.ascii_map.contains('#'));
        assert!(report.ascii_map.contains('*'));
        assert!(report.ascii_map.contains('E'));
    }

    #[test]
    fn route_card_mentions_core_sections() {
        let report = plan_room(&room()).unwrap();
        let card = render_route_card(&report);
        assert!(card.contains("Dead-zone checklist"));
        assert!(card.contains("Partial/time-box options"));
        assert!(card.contains("ASCII map"));
    }

    #[test]
    fn connected_components_counts_split_room() {
        let r = parse_room(r#"{"name":"split","width":3,"height":3,"obstacles":[{"id":"wall","rect":{"x":1,"y":0,"w":1,"h":3}}]}"#).unwrap();
        assert_eq!(connected_components(&r).unwrap(), 2);
    }
}
