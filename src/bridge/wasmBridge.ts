import init, {
  init_engine,
  init_engine_webgpu,
  engine_frame,
  engine_sim_step,
  engine_render_frame,
  engine_step,
  engine_tick,
  engine_render,
  send_command_to_engine,
  poll_events_from_engine,
  resize_canvas,
  handle_mouse_down,
  handle_mouse_up,
  handle_mouse_wheel,
  handle_key_down,
  handle_key_up,
  get_game_config_json,
} from '../wasm-pkg/rust_engine.js';
import { soundEngine } from '../audio/soundEngine';

export interface ResistancesConfig {
  physical: number;
  energy: number;
  explosive: number;
  arcane: number;
}

export interface UnitStatsConfig {
  name: string;
  short_name: string;
  description: string;
  hp: number;
  speed: number;
  attack_range: number;
  attack_damage: number;
  attack_cooldown: number;
  damage_type: 'Physical' | 'Energy' | 'Explosive' | 'Arcane';
  aoe_radius: number;
  resistances: ResistancesConfig;
  cost_minerals: number;
  cost_energy: number;
  training_time: number;
  percent_max_hp_dps?: number;
}

export interface BuildingStatsConfig {
  name: string;
  short_name: string;
  description: string;
  hp: number;
  cost_minerals: number;
  cost_energy: number;
  width: number;
  height: number;
  build_time: number;
  resistances: ResistancesConfig;
  supply_bonus: number;
  energy_per_sec: number;
  turret_range: number;
  turret_damage: number;
  turret_cooldown: number;
  turret_damage_type: 'Physical' | 'Energy' | 'Explosive' | 'Arcane';
  turret_projectile_speed: number;
  territory_radius: number;
  speed?: number;
  max_shield?: number;
  shield_recharge_interval?: number;
  turret_aoe_radius?: number;
  auto_spawn_interval?: number;
  auto_spawn_units?: Array<{ unit_type: string; count: number }>;
}

export interface EconomyConfig {
  starting_minerals: number;
  starting_energy: number;
  starting_supply: number;
  base_max_supply: number;
  base_energy_per_sec: number;
  worker_carry_capacity: number;
  worker_mining_time: number;
  worker_carry_capacity_upgraded: number;
  worker_mining_time_upgraded: number;
  converter_threshold: number;
  converter_energy_per_sec: number;
  converter_minerals_per_100_energy: number;
}

export interface TechItemConfig {
  name: string;
  branch: string;
  cost_minerals: number;
  cost_energy: number;
  research_time: number;
}

export interface SpecializationConfig {
  warship_spawn_interval: number;
  warship_spawn_units: Array<{ unit_type: string; count: number }>;
  forbidden_warlock_evolve_chance: number;
  forbidden_spell_cast_time: number;
  forbidden_spell_instant_pct: number;
  forbidden_spell_dot_pct: number;
  forbidden_spell_duration: number;
  forbidden_spell_radius: number;
  swordmaster_breakthrough_chance: number;
  swordmaster_regen_per_realm: number[];
  swordmaster_max_swords_per_realm: number[];
  swordmaster_sword_return_chance?: number[];
  swordmaster_hp_regen_pct_per_realm?: number[];
  super_titan_spawn_chance: number;
  super_titan_max_damage_pct: number;
  super_titan_tremor_interval: number;
  super_titan_tremor_radius: number;
  super_titan_tremor_damage: number;
  brood_queen_spawn_interval: number;
}

export interface GameConfigData {
  units: Record<string, UnitStatsConfig>;
  buildings: Record<string, BuildingStatsConfig>;
  economy: EconomyConfig;
  techs: Record<string, TechItemConfig>;
  specialization?: SpecializationConfig;
}

export type SpecializationPath = 'science' | 'magic' | 'monster';

export interface TechState {
  // Khoa học
  focused_laser: boolean;
  energy_shielding: boolean;
  dark_matter_rockets: boolean;
  titan_alloy_plating: boolean;

  // Ma thuật
  celestial_flying_swords: boolean;
  golden_bell_shield: boolean;
  corrosive_curse: boolean;
  void_cataclysm: boolean;

  // Quái vật
  primeval_scales: boolean;
  behemoth_mutation: boolean;
  acid_banelings: boolean;
  hive_proliferation: boolean;

  // Kinh tế & phụ trợ
  optical_drills: boolean;
  overcharged_reactors: boolean;
  fortified_blueprints: boolean;
  magnetic_rounds: boolean;
  exo_boosters: boolean;
  superheated_blades: boolean;
  overload_strike: boolean;

  active_researches?: ActiveResearch[];
  current_research: string | null;
  research_progress: number;
  research_total_time: number;
  chosen_specialization?: SpecializationPath | null;

  // Công nghệ mở rộng sau chuyên hóa
  warship_rapid_deploy?: boolean;
  warship_heavy_ordnance?: boolean;
  warship_reinforced_hull?: boolean;
  laser_artillery_rapid_assembly?: boolean;
  turret_long_range_optics?: boolean;
  forbidden_awakening?: boolean;
  mage_arcane_barrier?: boolean;
  swordmaster_enlightenment?: boolean;
  swordmaster_immortal_body?: boolean;
  apex_mutation_boost?: boolean;
  super_titan_colossus?: boolean;
  super_titan_earthshaker?: boolean;
  queen_rapid_spawning?: boolean;
  queen_carapace?: boolean;
  titan_swift_stride?: boolean;
}

export interface ActiveResearch {
  tech_id: string;
  branch: string;
  progress: number;
  total_time: number;
}

export type FormationType = 'Line' | 'Wedge' | 'Box' | 'Scatter' | 'Circle' | 'Column';

export interface AutoCondition {
  type:
    | 'Always'
    | 'SupplyNearCap'
    | 'UnitCountLessThan'
    | 'UnitCountGreaterThan'
    | 'MineralsGreaterThan'
    | 'EnergyGreaterThan'
    | 'ReactorPerConverterRatio'
    | 'BuildingCountLessThan';
  unit_type?: string;
  count?: number;
  amount?: number;
  building_type?: string;
}

export interface AutoAction {
  type: 'TrainUnit' | 'BuildStructure' | 'ResearchTech' | 'AttackWave' | 'Delay';
  unit_type?: string;
  building_type?: string;
  tech_id?: string;
  use_priority_queue?: boolean;
  count?: number;
  seconds?: number;
  formation?: FormationType | string;
}

export interface AutoCard {
  id: string;
  name: string;
  enabled: boolean;
  conditions: AutoCondition[];
  action: AutoAction;
}

export interface AutoLoop {
  id: string;
  name: string;
  enabled: boolean;
  current_card_index: number;
  current_card_progress: number;
  card_timer?: number;
  cards: AutoCard[];
}

export interface TurretDefenseLine {
  enabled: boolean;
  p1: [number, number];
  p2: [number, number];
  spacing: number;
  rows: number;
  row_spacing: number;
}

export interface AutoPlayConfig {
  enabled: boolean;
  priority_techs: string[];
  preferred_formation?: FormationType | string;
  preferred_specialization?: SpecializationPath | string | null;
  turret_defense: TurretDefenseLine;
  loops: AutoLoop[];
}

export function createDefaultAutoPlayConfig(): AutoPlayConfig {
  return {
    enabled: false,
    priority_techs: [],
    preferred_formation: 'Line',
    preferred_specialization: null,
    turret_defense: {
      enabled: true,
      p1: [691.42, 3825.74],
      p2: [974.26, 4108.58],
      spacing: 90,
      rows: 1,
      row_spacing: 80,
    },
    loops: [
      {
        id: 'loop_production',
        name: 'Sản Xuất',
        enabled: true,
        current_card_index: 0,
        current_card_progress: 0,
        card_timer: 0,
        cards: [
          {
            id: 'card_prod_worker',
            name: 'Mua 2 Thợ Mỏ',
            enabled: true,
            conditions: [{ type: 'UnitCountLessThan', unit_type: 'Engineer', count: 7 }],
            action: { type: 'TrainUnit', unit_type: 'Engineer', count: 2 },
          },
          {
            id: 'card_prod_supply',
            name: 'Xây SupplyDepot tránh kẹt',
            enabled: true,
            conditions: [{ type: 'SupplyNearCap' }],
            action: { type: 'BuildStructure', building_type: 'SupplyDepot', count: 1 },
          },
          {
            id: 'card_prod_reactor',
            name: 'Xây 2 PowerReactor',
            enabled: true,
            conditions: [{ type: 'BuildingCountLessThan', building_type: 'PowerReactor', count: 10 }],
            action: { type: 'BuildStructure', building_type: 'PowerReactor', count: 2 },
          },
          {
            id: 'card_prod_turret',
            name: 'Xây 2 TurretTower',
            enabled: true,
            conditions: [{ type: 'BuildingCountLessThan', building_type: 'TurretTower', count: 12 }],
            action: { type: 'BuildStructure', building_type: 'TurretTower', count: 2 },
          },
          {
            id: 'card_prod_tech',
            name: 'Nâng cấp Công Nghệ',
            enabled: true,
            conditions: [{ type: 'Always' }],
            action: {
              type: 'ResearchTech',
              tech_id: 'dark_matter_rockets',
              use_priority_queue: true,
            },
          },
          {
            id: 'card_prod_barracks',
            name: 'Xây 1 Barracks',
            enabled: true,
            conditions: [{ type: 'BuildingCountLessThan', building_type: 'Barracks', count: 6 }],
            action: { type: 'BuildStructure', building_type: 'Barracks', count: 1 },
          },
          {
            id: 'card_prod_converter',
            name: 'Xây EnergyConverter (>1200 Năng lượng)',
            enabled: true,
            conditions: [{ type: 'EnergyGreaterThan', amount: 1200 }],
            action: { type: 'BuildStructure', building_type: 'EnergyConverter', count: 1 },
          },
          {
            id: 'card_prod_delay',
            name: 'Tạm nghỉ sản xuất (Delay 2s)',
            enabled: true,
            conditions: [{ type: 'Always' }],
            action: { type: 'Delay', seconds: 2.0 },
          },
        ],
      },
      {
        id: 'loop_military',
        name: 'Quân Sự',
        enabled: true,
        current_card_index: 0,
        current_card_progress: 0,
        card_timer: 0,
        cards: [
          {
            id: 'card_mil_attack',
            name: 'Tự động tấn công (>20 Lính)',
            enabled: true,
            conditions: [{ type: 'UnitCountGreaterThan', unit_type: 'Combat', count: 20 }],
            action: { type: 'AttackWave' },
          },
          {
            id: 'card_mil_delay',
            name: 'Nghỉ lệnh hành quân (Delay 2s)',
            enabled: true,
            conditions: [{ type: 'Always' }],
            action: { type: 'Delay', seconds: 2.0 },
          },
        ],
      },
    ],
  };
}

export interface PlayerSlotConfig {
  slot_index: number;
  active: boolean;
  faction: number;
  is_human: boolean;
}

export interface EngineSyncState {
  player_minerals: number;
  player_energy: number;
  player_supply: number;
  player_max_supply: number;
  player_formation?: FormationType | string;
  tech_state: TechState;
  autoplay_state: AutoPlayConfig;
  game_time: number;
  is_paused: boolean;
  game_speed?: number;
}

export type EngineEventCallback = (
  type: string,
  payload?: any
) => void;

class WasmBridge {
  private isInitialized = false;
  private eventListeners: EngineEventCallback[] = [];
  public mouseX = 0;
  public mouseY = 0;
  public isWebGpu = false;

  public async initialize(
    canvas: HTMLCanvasElement,
    uiCanvas?: HTMLCanvasElement | null,
    topBarCanvas?: HTMLCanvasElement | null,
    minimapCanvas?: HTMLCanvasElement | null,
    selectionCanvas?: HTMLCanvasElement | null,
    commandCardCanvas?: HTMLCanvasElement | null,
    overlayCanvas?: HTMLCanvasElement | null
  ): Promise<boolean> {
    if (this.isInitialized) return this.isWebGpu;
    await init();

    try {
      this.isWebGpu = await init_engine_webgpu(
        canvas,
        uiCanvas,
        topBarCanvas,
        minimapCanvas,
        selectionCanvas,
        commandCardCanvas,
        overlayCanvas
      );
      if (this.isWebGpu) {
        console.log(
          '%c[WGPU] Engine initialized with Multi-Canvas GPU acceleration!',
          'color: #10b981; font-weight: bold;'
        );
      }
    } catch (e) {
      console.warn('init_engine_webgpu error, fallback to 2d:', e);
      init_engine(canvas);
      this.isWebGpu = false;
    }
    this.isInitialized = true;
    return this.isWebGpu;
  }

  /**
   * Vòng lặp 1 (Độc lập): Cập nhật logic mô phỏng cố định 60Hz theo thời gian thực.
   */
  public simStep(nowMs: number) {
    if (!this.isInitialized) return;
    const flags = engine_sim_step(nowMs);
    if (flags !== 0) {
      this.pollEvents();
    }
  }

  /**
   * Vòng lặp 2 (Độc lập): Chỉ dựng hình (Render) và nội suy vị trí theo FPS.
   */
  public renderFrame(nowMs: number) {
    if (!this.isInitialized) return;
    const flags = engine_render_frame(nowMs, this.mouseX, this.mouseY);
    if (flags !== 0) {
      this.pollEvents();
    }
  }

  /**
   * Vòng lặp kết hợp (giữ tương thích ngược)
   */
  public frame(nowMs: number, shouldRender: boolean) {
    if (!this.isInitialized) return;
    const flags = engine_frame(nowMs, this.mouseX, this.mouseY, shouldRender);
    if (flags !== 0) {
      this.pollEvents();
    }
  }

  public tick(dt: number) {
    if (!this.isInitialized) return;
    engine_tick(dt);
    this.pollEvents();
  }

  public render(alpha?: number) {
    if (!this.isInitialized) return;
    engine_render(alpha ?? 1.0);
  }

  public pollEvents() {
    const rawEvents = poll_events_from_engine();
    if (rawEvents && rawEvents !== '[]') {
      try {
        const events = JSON.parse(rawEvents);
        for (const ev of events) {
          if (ev.type === 'PlaySound') {
            soundEngine.playSound(ev.sound);
          }
          this.notifyListeners(ev.type, ev);
        }
      } catch (err) {
        console.error('Failed to parse events from Wasm:', err);
      }
    }
  }

  public step(dt: number) {
    if (!this.isInitialized) return;
    engine_step(dt);
    this.pollEvents();
  }

  public sendCommand(cmd: any) {
    if (!this.isInitialized) return;
    send_command_to_engine(JSON.stringify(cmd));
  }

  public getGameConfig(): GameConfigData | null {
    if (!this.isInitialized) return null;
    try {
      const raw = get_game_config_json();
      if (raw) {
        return JSON.parse(raw);
      }
    } catch (e) {
      console.error('Failed to get game config:', e);
    }
    return null;
  }

  public setFormation(formation: FormationType | string) {
    this.sendCommand({
      type: 'SetFormation',
      formation,
    });
  }

  public setGameSpeed(speed: number) {
    this.sendCommand({
      type: 'SetGameSpeed',
      speed: Math.min(2.0, Math.max(1.0, speed)),
    });
  }

  public subscribe(cb: EngineEventCallback) {
    this.eventListeners.push(cb);
    return () => {
      this.eventListeners = this.eventListeners.filter((l) => l !== cb);
    };
  }

  private notifyListeners(type: string, payload: any) {
    this.eventListeners.forEach((l) => l(type, payload));
  }

  public resize(w: number, h: number, dpr?: number) {
    if (!this.isInitialized) return;
    resize_canvas(w, h, dpr ?? window.devicePixelRatio ?? 1.0);
  }

  public onMouseDown(button: number, x: number, y: number) {
    if (!this.isInitialized) return;
    handle_mouse_down(button, x, y);
  }

  public onMouseUp(button: number, x: number, y: number) {
    if (!this.isInitialized) return;
    handle_mouse_up(button, x, y);
  }

  public onMouseMove(x: number, y: number) {
    this.mouseX = x;
    this.mouseY = y;
  }

  public onMouseWheel(deltaY: number) {
    if (!this.isInitialized) return;
    handle_mouse_wheel(deltaY);
  }

  public onKeyDown(key: string) {
    if (!this.isInitialized) return;
    handle_key_down(key);
  }

  public onKeyUp(key: string) {
    if (!this.isInitialized) return;
    handle_key_up(key);
  }
}

export const wasmBridge = new WasmBridge();

