import React, { useMemo, useState } from 'react';
import {
  X,
  BookOpen,
  Users,
  Building2,
  Cpu,
  Bot,
  Swords,
  Shield,
  Zap,
  Gem,
  Crosshair,
  Layers,
  Sparkles,
  Flame,
  Compass,
  Search,
  Lock,
} from 'lucide-react';
import { GameConfigData } from '../bridge/wasmBridge';
import { TECH_NODES } from './TechTreeModal';

interface GuideModalProps {
  isOpen: boolean;
  onClose: () => void;
  gameConfig?: GameConfigData | null;
  autoPause?: boolean;
  isInGame?: boolean;
}

type GuideTab = 'overview' | 'units' | 'buildings' | 'techtree' | 'autoplay' | 'presets';

export const GuideModal: React.FC<GuideModalProps> = ({
  isOpen,
  onClose,
  gameConfig,
  autoPause = true,
  isInGame = false,
}) => {
  const [activeTab, setActiveTab] = useState<GuideTab>('overview');
  const [unitFilter, setUnitFilter] = useState<'all' | 'basic' | 'science' | 'magic' | 'monster'>('all');
  const [unitSearch, setUnitSearch] = useState('');

  const baseTechs = useMemo(() => TECH_NODES.filter((t) => !t.requiredSpecialization), []);
  const extendedTechs = useMemo(() => TECH_NODES.filter((t) => Boolean(t.requiredSpecialization)), []);

  if (!isOpen) return null;

  // Fallback data nếu gameConfig chưa kịp load
  const unitsData = gameConfig?.units || {};
  const buildingsData = gameConfig?.buildings || {};
  const ecoData = gameConfig?.economy || {
    starting_minerals: 200,
    starting_energy: 50,
    starting_supply: 4,
    base_max_supply: 10,
    base_energy_per_sec: 2.0,
    converter_threshold: 1000,
    converter_energy_per_sec: 100,
    converter_minerals_per_100_energy: 50,
  };

  const unitList = [
    {
      id: 'Engineer',
      category: 'basic',
      categoryName: 'Cơ Bản // Kinh Tế',
      fallbackName: 'ENGINEER // WORKER',
      fallbackDesc: 'Huấn luyện thợ mỏ / kỹ sư xây dựng. Thu thập khoáng sản và kiến thiết các công trình căn cứ.',
      hp: 90,
      speed: 60,
      range: 30,
      dmg: 5,
      cd: 1.0,
      dmgType: 'Physical',
      aoe: 0,
      minerals: 50,
      energy: 0,
      time: 5,
      res: { physical: 0.05, energy: 0, explosive: 0, arcane: 0 },
      reqTech: null,
      special: 'Có khả năng khai thác mỏ quặng và thi công xây dựng công trình.',
    },
    {
      id: 'ShockTrooper',
      category: 'basic',
      categoryName: 'Cơ Bản // Tiên Phong',
      fallbackName: 'STRIKER // SHOCK TROOPER',
      fallbackDesc: 'Kiếm sĩ Plasma, chạy nhanh, chém mạnh.',
      hp: 160,
      speed: 70,
      range: 40,
      dmg: 22,
      cd: 0.8,
      dmgType: 'Energy',
      aoe: 0,
      minerals: 75,
      energy: 0,
      time: 7,
      res: { physical: 0.15, energy: 0.2, explosive: 0.05, arcane: 0.1 },
      reqTech: null,
      special: 'Tốc độ di chuyển cao (70), chém nhanh sát thương Năng Lượng.',
    },
    {
      id: 'Rifleman',
      category: 'basic',
      categoryName: 'Cơ Bản // Tầm Xa',
      fallbackName: 'MARKSMAN // RIFLEMAN',
      fallbackDesc: 'Xạ thủ súng trường tầm xa.',
      hp: 120,
      speed: 55,
      range: 160,
      dmg: 14,
      cd: 1.1,
      dmgType: 'Physical',
      aoe: 0,
      minerals: 100,
      energy: 20,
      time: 8,
      res: { physical: 0.1, energy: 0.05, explosive: 0.05, arcane: 0.05 },
      reqTech: null,
      special: 'Tầm bắn cơ bản 160px. Cường hóa thêm tầm bắn qua nâng cấp Đạn Từ Tính.',
    },
    {
      id: 'Vanguard',
      category: 'science',
      categoryName: 'Khoa Học // Phòng Hộ',
      fallbackName: 'VANGUARD // SHIELDER',
      fallbackDesc: 'Vệ binh khiên chắn năng lượng, mỗi 5s nhận khiên 100.',
      hp: 320,
      speed: 45,
      range: 45,
      dmg: 18,
      cd: 1.2,
      dmgType: 'Physical',
      aoe: 0,
      minerals: 150,
      energy: 50,
      time: 12,
      res: { physical: 0.4, energy: 0.5, explosive: 0.4, arcane: 0.3 },
      reqTech: 'Khiên Lượng Tử (Energy Shielding)',
      special: 'Tự động hồi phục lá chắn Khiên Năng Lượng 100 HP mỗi 5 giây.',
    },
    {
      id: 'LaserMarksman',
      category: 'science',
      categoryName: 'Khoa Học // Công Kích',
      fallbackName: 'SIEGE // LASER MARKSMAN',
      fallbackDesc: 'Tia Laser liên tục mỗi 0.2s, sát thương tăng dần theo thời gian.',
      hp: 110,
      speed: 47.5,
      range: 220,
      dmg: 1,
      cd: 0.2,
      dmgType: 'Energy',
      aoe: 0,
      minerals: 175,
      energy: 100,
      time: 15,
      res: { physical: 0.05, energy: 0.3, explosive: 0, arcane: 0.15 },
      reqTech: 'Tụ Quang Lượng Tử (Focused Laser)',
      special: 'Mỗi đòn bắn trúng tích stack tăng sát thương dồn dập lên cùng mục tiêu.',
    },
    {
      id: 'DarkRocketeer',
      category: 'science',
      categoryName: 'Khoa Học // Hắc Khoa Kỹ',
      fallbackName: 'DARK TECH // ROCKETEER',
      fallbackDesc: 'Bệ phóng Rocket nổ AoE tầm xa.',
      hp: 140,
      speed: 47.5,
      range: 200,
      dmg: 50,
      cd: 1.5,
      dmgType: 'Explosive',
      aoe: 50,
      minerals: 160,
      energy: 80,
      time: 14,
      res: { physical: 0.2, energy: 0.1, explosive: 0.35, arcane: 0.05 },
      reqTech: 'Bệ Phóng Rocket (Dark Matter Rockets)',
      special: 'Sát thương Nổ AoE bán kính 50px cực mạnh quét sạch cụm lính địch.',
    },
    {
      id: 'TaoistSwordmaster',
      category: 'magic',
      categoryName: 'Ma Thuật // Tiên Đạo',
      fallbackName: 'CELESTIAL // SWORDMASTER',
      fallbackDesc: 'Ngự phi kiếm chân khí Arcane, tích 1 kiếm/s (tối đa 7), hồi 3% MaxHP/s, tốc đánh 0.1s.',
      hp: 170,
      speed: 65,
      range: 140,
      dmg: 40,
      cd: 0.1,
      dmgType: 'Arcane',
      aoe: 10,
      minerals: 180,
      energy: 90,
      time: 15,
      res: { physical: 0.15, energy: 0.35, explosive: 0.15, arcane: 0.45 },
      reqTech: 'Ngự Kiếm Thuật (Celestial Flying Swords)',
      special: 'Tích trữ tối đa 7 phi kiếm (hồi 1 kiếm/s), tự hồi 3% MaxHP/s. Phóng kiếm liên thanh bỏ qua 50% Kháng Vật Lý. Khi giết địch (nếu chọn nhánh Ma Thuật) có tỉ lệ đột phá Nguyên Anh.',
    },
    {
      id: 'SwordmasterNascentSoul',
      category: 'magic',
      categoryName: 'Ma Thuật // Nguyên Anh',
      fallbackName: 'SWORDMASTER // NGUYÊN ANH',
      fallbackDesc: 'Đột phá cảnh giới 1 từ TaoistSwordmaster khi tiêu diệt kẻ địch bằng phi kiếm.',
      hp: 210,
      speed: 67.5,
      range: 150,
      dmg: 44,
      cd: 0.1,
      dmgType: 'Arcane',
      aoe: 10,
      minerals: 240,
      energy: 130,
      time: 18,
      res: { physical: 0.2, energy: 0.4, explosive: 0.2, arcane: 0.5 },
      reqTech: 'Đột phá từ TaoistSwordmaster (Nhánh Ma Thuật)',
      special: 'Tích tối đa 8 phi kiếm (hồi 2 kiếm/s), tự hồi 5% MaxHP/s, tầm bắn 150px, 44 Arcane xuyên giáp. Kiếm khí có 30% tỉ lệ quay trở về để đánh tiếp.',
    },
    {
      id: 'SwordmasterSpiritSevering',
      category: 'magic',
      categoryName: 'Ma Thuật // Hóa Thần',
      fallbackName: 'SWORDMASTER // HÓA THẦN',
      fallbackDesc: 'Đột phá cảnh giới 2 từ Kiếm Tiên Nguyên Anh khi hạ gục kẻ địch.',
      hp: 260,
      speed: 71,
      range: 160,
      dmg: 48,
      cd: 0.1,
      dmgType: 'Arcane',
      aoe: 10,
      minerals: 320,
      energy: 180,
      time: 22,
      res: { physical: 0.25, energy: 0.45, explosive: 0.25, arcane: 0.55 },
      reqTech: 'Đột phá từ Kiếm Tiên Nguyên Anh',
      special: 'Tích tối đa 9 phi kiếm (hồi 3 kiếm/s), tự hồi 7% MaxHP/s, tầm bắn 160px, 48 Arcane. Kiếm khí có 40% tỉ lệ quay trở về để đánh tiếp.',
    },
    {
      id: 'SwordmasterTribulation',
      category: 'magic',
      categoryName: 'Ma Thuật // Độ Kiếp',
      fallbackName: 'SWORDMASTER // ĐỘ KIẾP',
      fallbackDesc: 'Cảnh giới tối thượng của Kiếm Tiên sau khi vượt qua Hóa Thần.',
      hp: 320,
      speed: 75,
      range: 175,
      dmg: 52,
      cd: 0.1,
      dmgType: 'Arcane',
      aoe: 10,
      minerals: 420,
      energy: 250,
      time: 26,
      res: { physical: 0.3, energy: 0.5, explosive: 0.3, arcane: 0.65 },
      reqTech: 'Đột phá từ Kiếm Tiên Hóa Thần',
      special: 'Cảnh giới đỉnh cao: tích tối đa 10 phi kiếm (hồi 4 kiếm/s), tự hồi 10% MaxHP/s, tầm 175px, 52 Arcane. Kiếm khí có 50% tỉ lệ quay trở về để đánh tiếp.',
    },
    {
      id: 'VoidWarlock',
      category: 'magic',
      categoryName: 'Ma Thuật // Hư Không',
      fallbackName: 'VOID // SHADOW WARLOCK',
      fallbackDesc: 'Mỗi 2s triệu hồi vòng ma thuật tồn tại 5s, đốt 10% HP tối đa mỗi giây.',
      hp: 135,
      speed: 50,
      range: 175,
      dmg: 0,
      cd: 2.0,
      dmgType: 'Arcane',
      aoe: 75,
      minerals: 200,
      energy: 120,
      time: 16,
      res: { physical: 0.1, energy: 0.25, explosive: 0.2, arcane: 0.5 },
      reqTech: 'Bộc Phá Hư Không (Void Cataclysm)',
      special: 'Triệu hồi pháp trận bán kính 75px tồn tại 5s, đốt 10% Max HP/giây của tất cả kẻ địch bên trong!',
    },
    {
      id: 'BehemothTitan',
      category: 'monster',
      categoryName: 'Quái Vật // Cự Thú',
      fallbackName: 'BEHEMOTH // TITAN',
      fallbackDesc: 'Cự thú HP khủng, dậm chấn động diện rộng.',
      hp: 650,
      speed: 30,
      range: 55,
      dmg: 40,
      cd: 1.5,
      dmgType: 'Physical',
      aoe: 35,
      minerals: 250,
      energy: 100,
      time: 20,
      res: { physical: 0.5, energy: 0.2, explosive: 0.2, arcane: 0.1 },
      reqTech: 'Biến Dị Khổng Lồ (Behemoth Mutation)',
      special: 'Máu cực trâu (650 HP), Kháng vật lý 50%, đòn đánh lan diện rộng 35px.',
    },
    {
      id: 'AcidBaneling',
      category: 'monster',
      categoryName: 'Quái Vật // Cảm Tử',
      fallbackName: 'SWARM // ACID BANELING',
      fallbackDesc: 'Bọ cảm tử tự nổ axit AoE cực lớn, x2 sát thương lên công trình.',
      hp: 100,
      speed: 160,
      range: 25,
      dmg: 90,
      cd: 0.5,
      dmgType: 'Explosive',
      aoe: 70,
      minerals: 60,
      energy: 30,
      time: 6,
      res: { physical: 0.05, energy: 0.05, explosive: 0.2, arcane: 0.2 },
      reqTech: 'Bọ Độc Cảm Tử (Acid Banelings)',
      special: 'Tự nổ AoE 70px gây 90 sát thương Nổ, ĐẶC BIỆT GẤP ĐÔI SÁT THƯƠNG (180 DMG) lên Công Trình!',
    },
    {
      id: 'ForbiddenWarlock',
      category: 'magic',
      categoryName: 'Ma Thuật // Tối Thượng',
      fallbackName: 'ARCHMAGE // FORBIDDEN WARLOCK',
      fallbackDesc: 'Tiến hóa ngẫu nhiên khi VoidWarlock hạ gục mục tiêu bằng ma pháp (sau khi chọn hướng Ma Thuật).',
      hp: 240,
      speed: 52.5,
      range: 210,
      dmg: 0,
      cd: 3.0,
      dmgType: 'Arcane',
      aoe: 125,
      minerals: 320,
      energy: 220,
      time: 24,
      res: { physical: 0.2, energy: 0.35, explosive: 0.25, arcane: 0.65 },
      reqTech: 'Hướng Chuyên Hóa: Ma Thuật (Full 19/19 Tech)',
      special: 'Tầm dùng chiêu xa (210px). Niệm 2s gọi Cấm Chú nổ tức thì 50% MaxHP + đốt 10% MaxHP/s trong 5s. Nếu dùng Cấm Chú giết địch hoặc phá hủy công trình có tỉ lệ thăng cấp thành Hiền Giả.',
    },
    {
      id: 'Sage',
      category: 'magic',
      categoryName: 'Ma Thuật // Hiền Giả',
      fallbackName: 'ASCENDED // SAGE',
      fallbackDesc: 'Thăng cấp từ Cấm Chú Pháp Sư khi dùng Cấm Chú phá hủy công trình hoặc tiêu diệt kẻ địch.',
      hp: 340,
      speed: 56,
      range: 240,
      dmg: 0,
      cd: 2.8,
      dmgType: 'Arcane',
      aoe: 140,
      minerals: 450,
      energy: 320,
      time: 30,
      res: { physical: 0.25, energy: 0.45, explosive: 0.3, arcane: 0.75 },
      reqTech: 'Thăng cấp từ ForbiddenWarlock',
      special: 'Thi triển Cấm Chú TỨC THÌ không cần niệm phép (nổ 50% MaxHP + đốt 12%/s x5s trên R=140px). Dùng chung mọi nâng cấp class Pháp Sư.',
    },
    {
      id: 'SuperTitan',
      category: 'monster',
      categoryName: 'Quái Vật // Tối Thượng',
      fallbackName: 'APEX // SUPER TITAN',
      fallbackDesc: 'Ngẫu nhiên biến dị từ BehemothTitan sau khi chọn hướng Quái Vật.',
      hp: 1400,
      speed: 32.5,
      range: 65,
      dmg: 75,
      cd: 1.3,
      dmgType: 'Physical',
      aoe: 55,
      minerals: 450,
      energy: 200,
      time: 28,
      res: { physical: 0.6, energy: 0.35, explosive: 0.35, arcane: 0.25 },
      reqTech: 'Hướng Chuyên Hóa: Quái Vật (Full 19/19 Tech)',
      special: 'Sát thương tối đa nhận phải mỗi lần không vượt quá 5% MaxHP. Gây chấn động AoE khi di chuyển và tấn công.',
    },
    {
      id: 'BroodQueen',
      category: 'monster',
      categoryName: 'Quái Vật // Tối Thượng',
      fallbackName: 'SWARM // BROOD QUEEN',
      fallbackDesc: 'Sản xuất trực tiếp trong Barracks sau khi chọn hướng Quái Vật. Không có đòn đánh.',
      hp: 420,
      speed: 42.5,
      range: 0,
      dmg: 0,
      cd: 6.0,
      dmgType: 'Explosive',
      aoe: 0,
      minerals: 280,
      energy: 180,
      time: 18,
      res: { physical: 0.25, energy: 0.2, explosive: 0.3, arcane: 0.3 },
      reqTech: 'Hướng Chuyên Hóa: Quái Vật (Full 19/19 Tech)',
      special: 'Không tấn công trực tiếp, định kỳ (6s) đẻ AcidBaneling miễn phí trong giới hạn Supply.',
    },
  ];

  const buildingList = [
    {
      id: 'CommandCenter',
      fallbackName: 'HQ COMMAND CENTER',
      fallbackDesc: 'Trung tâm chỉ huy đầu não. Sản xuất ENGINEER // WORKER, tiếp nhận khoáng sản và tự trang bị vũ khí phòng vệ tầm xa.',
      hp: 2000,
      minerals: 400,
      energy: 0,
      time: 15,
      width: 90,
      height: 90,
      supply: 10,
      energyRate: 0,
      weapon: 'Súng phòng thủ 100 DMG, tầm bắn 250px, hồi 1.0s',
      res: { physical: 0.8, energy: 0.6, explosive: 0.25, arcane: 0.2 },
    },
    {
      id: 'SupplyDepot',
      fallbackName: 'SUPPLY DEPOT',
      fallbackDesc: 'Kho cung ứng hậu cần quân đội. Mở rộng giới hạn trần dân số để duy trì quân đoàn đông đảo.',
      hp: 800,
      minerals: 100,
      energy: 0,
      time: 8,
      width: 60,
      height: 60,
      supply: 8,
      energyRate: 0,
      weapon: 'Không trang bị vũ khí',
      res: { physical: 0.2, energy: 0.15, explosive: 0.1, arcane: 0.05 },
    },
    {
      id: 'PowerReactor',
      fallbackName: 'POWER REACTOR',
      fallbackDesc: 'Lò phản ứng năng lượng lượng tử. Liên tục sản sinh Năng lượng (Energy) để phục vụ công nghệ và quân chủng cấp cao.',
      hp: 700,
      minerals: 120,
      energy: 0,
      time: 10,
      width: 60,
      height: 60,
      supply: 0,
      energyRate: 8,
      weapon: 'Không trang bị vũ khí',
      res: { physical: 0.15, energy: 0.25, explosive: 0.05, arcane: 0.15 },
    },
    {
      id: 'Barracks',
      fallbackName: 'BARRACKS',
      fallbackDesc: 'Doanh trại quân đội tối tân. Đào tạo các binh chủng chiến đấu từ bộ binh cơ bản đến đơn vị tối thượng (kể cả Bọ Nữ Hoàng).',
      hp: 1200,
      minerals: 150,
      energy: 0,
      time: 12,
      width: 80,
      height: 70,
      supply: 0,
      energyRate: 0,
      weapon: 'Không trang bị vũ khí',
      res: { physical: 0.35, energy: 0.2, explosive: 0.25, arcane: 0.15 },
    },
    {
      id: 'TurretTower',
      fallbackName: 'TURRET TOWER',
      fallbackDesc: 'TURRET TOWER phòng thủ tự động. Tự động truy quét và bắn tỉa các mục tiêu thâm nhập với chỉ số chống chịu kiên cố.',
      hp: 900,
      minerals: 125,
      energy: 50,
      time: 10,
      width: 50,
      height: 50,
      supply: 0,
      energyRate: 0,
      weapon: 'Pháo Năng Lượng 25 DMG, tầm bắn 250px, hồi 1.0s (Nâng cấp bắn AoE)',
      res: { physical: 0.85, energy: 0.6, explosive: 0.35, arcane: 0.3 },
    },
    {
      id: 'EnergyConverter',
      fallbackName: 'ENERGY CONVERTER',
      fallbackDesc: 'Trạm chuyển hóa vật chất năng lượng. Khi năng lượng tích lũy vượt quá 1000⚡, tự động chuyển đổi sang Khoáng sản Vàng💎.',
      hp: 850,
      minerals: 150,
      energy: 50,
      time: 12,
      width: 65,
      height: 65,
      supply: 0,
      energyRate: 0,
      weapon: 'Không trang bị vũ khí',
      res: { physical: 0.25, energy: 0.35, explosive: 0.1, arcane: 0.25 },
    },
    {
      id: 'Warship',
      fallbackName: 'ORBITAL // WARSHIP',
      fallbackDesc: 'Chiến hạm (hướng Khoa Học): công trình di chuyển được do Kỹ sư xây (territory_radius = 0). Tự đẻ 2 Vanguard + 2 LaserMarksman + 2 DarkRocketeer định kỳ không tốn tài nguyên (trong giới hạn Supply).',
      hp: 2400,
      minerals: 500,
      energy: 350,
      time: 25,
      width: 100,
      height: 70,
      supply: 0,
      energyRate: 0,
      weapon: 'Bệ phóng Rocket 65 Explosive AoE 55px, tầm bắn 280px',
      res: { physical: 0.55, energy: 0.45, explosive: 0.35, arcane: 0.25 },
    },
    {
      id: 'LaserArtillery',
      fallbackName: 'PRISM // LASER ARTILLERY',
      fallbackDesc: 'Xe pháo lazer (hướng Khoa Học): công trình di chuyển được do Kỹ sư xây (territory_radius = 0). Có khiên năng lượng tự hồi.',
      hp: 1100,
      minerals: 320,
      energy: 220,
      time: 18,
      width: 70,
      height: 55,
      supply: 0,
      energyRate: 0,
      weapon: 'Tia Laser tích stack (1 + 2/stack) mỗi 0.2s, tầm bắn 260px + Khiên 300',
      res: { physical: 0.4, energy: 0.5, explosive: 0.25, arcane: 0.2 },
    },
  ];

  const damageTypeMeta: Record<string, { label: string; badgeClass: string }> = {
    Physical: { label: '⚔️ Vật Lý', badgeClass: 'bg-slate-900 text-amber-300 border-amber-600/50' },
    Energy: { label: '⚡ Năng Lượng', badgeClass: 'bg-cyan-950/70 text-cyan-300 border-cyan-500/50' },
    Explosive: { label: '💥 Nổ AoE', badgeClass: 'bg-orange-950/70 text-orange-300 border-orange-500/50' },
    Arcane: { label: '✨ Ma Thuật', badgeClass: 'bg-purple-950/70 text-purple-300 border-purple-500/50' },
  };

  const unitCounts = {
    all: unitList.length,
    basic: unitList.filter((u) => u.category === 'basic').length,
    science: unitList.filter((u) => u.category === 'science').length,
    magic: unitList.filter((u) => u.category === 'magic').length,
    monster: unitList.filter((u) => u.category === 'monster').length,
  };

  const filteredUnits = unitList.filter((u) => {
    if (unitFilter !== 'all' && u.category !== unitFilter) return false;
    if (!unitSearch.trim()) return true;
    const q = unitSearch.trim().toLowerCase();
    const cfg = unitsData[u.id];
    const name = (cfg?.name || u.fallbackName).toLowerCase();
    const desc = (cfg?.description || u.fallbackDesc).toLowerCase();
    return name.includes(q) || desc.includes(q) || u.special.toLowerCase().includes(q);
  });

  const staticBuildings = buildingList.filter((b) => b.id !== 'Warship' && b.id !== 'LaserArtillery');
  const mobileBuildings = buildingList.filter((b) => b.id === 'Warship' || b.id === 'LaserArtillery');

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/85 backdrop-blur-md p-3 md:p-6 font-sans text-slate-200">
      <div className="relative bg-[#030d1a] border-2 border-cyan-500/70 rounded-2xl w-[96vw] max-w-6xl h-[90vh] min-h-[680px] max-h-[920px] shadow-[0_0_50px_rgba(0,229,255,0.25)] flex flex-col overflow-hidden">
        {/* Header Modal */}
        <div className="flex items-center justify-between px-6 py-4 border-b border-cyan-900/60 bg-slate-950/80 shrink-0">
          <div className="flex items-center gap-3">
            <div className="p-2.5 rounded-xl bg-cyan-950/90 border border-cyan-500/80 text-cyan-400 shadow-sm">
              <BookOpen className="w-6 h-6" />
            </div>
            <div>
              <h2 className="text-base md:text-xl font-black font-mono text-white tracking-wider flex items-center gap-2">
                BATTLEFIELD BLUEPRINT <span className="text-cyan-400">// CẨM NANG CHIẾN THUẬT</span>
              </h2>
              <p className="text-xs md:text-sm text-slate-400 mt-0.5">
                Hướng dẫn luật chơi, thông số {unitList.length} binh chủng, {buildingList.length} công trình, {baseTechs.length} tech cơ bản &amp; {extendedTechs.length} tech mở rộng
              </p>
            </div>
          </div>
          <button
            onClick={onClose}
            className="p-2 rounded-lg bg-slate-900/80 border border-slate-700 hover:border-cyan-400 text-slate-400 hover:text-white transition-all cursor-pointer"
          >
            <X className="w-6 h-6" />
          </button>
        </div>

        {/* Thanh điều hướng Buttons (Tabs) */}
        <div className="px-6 py-3 bg-slate-950/60 border-b border-slate-800 flex items-center gap-2 overflow-x-auto shrink-0 select-none font-mono">
          {[
            { id: 'overview', label: 'TỔNG QUAN & PHÍM TẮT', icon: Compass },
            { id: 'units', label: `BINH CHỦNG (${unitList.length})`, icon: Users },
            { id: 'buildings', label: `CÔNG TRÌNH (${buildingList.length})`, icon: Building2 },
            { id: 'techtree', label: 'CÂY CÔNG NGHỆ [T]', icon: Cpu },
            { id: 'autoplay', label: 'TỰ ĐỘNG AUTO [B]', icon: Bot },
            { id: 'presets', label: 'ĐA PHE & 8P', icon: Swords },
          ].map((tab) => {
            const Icon = tab.icon;
            const isActive = activeTab === tab.id;
            return (
              <button
                key={tab.id}
                onClick={() => setActiveTab(tab.id as GuideTab)}
                className={`flex items-center gap-2 px-3.5 py-2 rounded-xl text-xs md:text-sm font-bold transition-all shrink-0 cursor-pointer border ${
                  isActive
                    ? 'bg-cyan-950 border-cyan-400 text-cyan-300 shadow-[0_0_12px_rgba(0,229,255,0.3)]'
                    : 'bg-slate-900/50 border-slate-800 text-slate-400 hover:text-slate-200 hover:border-slate-700'
                }`}
              >
                <Icon className={`w-4 h-4 ${isActive ? 'text-cyan-400' : 'text-slate-500'}`} />
                <span>{tab.label}</span>
              </button>
            );
          })}
        </div>

        {/* Nội dung Tab */}
        <div className="flex-1 overflow-y-auto p-6 space-y-6 text-sm">
          {/* TAB 1: TỔNG QUAN & ĐIỀU KHIỂN */}
          {activeTab === 'overview' && (
            <div className="space-y-6">
              {/* Box Giới thiệu */}
              <div className="p-4 rounded-xl border border-cyan-800/60 bg-cyan-950/20">
                <h3 className="text-sm md:text-base font-bold text-cyan-300 mb-2 flex items-center gap-2">
                  <Sparkles className="w-5 h-5 text-cyan-400" /> MỤC TIÊU CHIẾN DỊCH:
                </h3>
                <p className="text-xs md:text-sm text-slate-200 leading-relaxed">
                  Bạn là Chỉ Huy tối cao của một tiền đồn quân sự. Mục tiêu của bạn là khai thác mỏ tài nguyên,
                  sản sinh năng lượng, củng cố hàng rào phòng ngự, nghiên cứu các công nghệ tiến hóa và chỉ huy
                  đội quân quét sạch mọi công trình, căn cứ của các phe đối địch trên bản đồ!
                </p>
              </div>

              {/* Hệ thống Tài nguyên & Kinh tế */}
              <div>
                <h3 className="text-xs md:text-sm font-bold text-slate-200 uppercase tracking-wider mb-3 flex items-center gap-2">
                  <Gem className="w-4 h-4 text-cyan-400" /> Hệ Thống Kinh Tế Chiến Trường:
                </h3>
                <div className="grid grid-cols-1 md:grid-cols-3 gap-3.5">
                  <div className="p-4 rounded-xl border border-sky-800/60 bg-sky-950/25">
                    <div className="flex items-center gap-2 text-cyan-400 font-bold mb-1.5 text-xs md:text-sm">
                      <span>💎 KHOÁNG SẢN (MINERALS)</span>
                    </div>
                    <p className="text-xs md:text-sm text-slate-300 leading-relaxed">
                      Khai thác từ các mỏ quặng xanh dương bằng ENGINEER // WORKER. Tài nguyên thiết yếu để xây dựng
                      công trình và tuyển mộ quân đội.
                    </p>
                  </div>

                  <div className="p-4 rounded-xl border border-purple-800/60 bg-purple-950/25">
                    <div className="flex items-center gap-2 text-purple-400 font-bold mb-1.5 text-xs md:text-sm">
                      <span>⚡ NĂNG LƯỢNG (ENERGY)</span>
                    </div>
                    <p className="text-xs md:text-sm text-slate-300 leading-relaxed">
                      Sản sinh liên tục qua các Lò Phản Ứng (POWER REACTOR). Dùng để nghiên cứu công nghệ, đào tạo
                      binh chủng cao cấp và nạp đạn cho TURRET TOWER.
                    </p>
                  </div>

                  <div className="p-4 rounded-xl border border-amber-800/60 bg-amber-950/25">
                    <div className="flex items-center gap-2 text-amber-400 font-bold mb-1.5 text-xs md:text-sm">
                      <span>👥 DÂN SỐ (SUPPLY)</span>
                    </div>
                    <p className="text-xs md:text-sm text-slate-300 leading-relaxed">
                      Giới hạn quân số hiện tại. Khởi đầu là {ecoData.starting_supply}/{ecoData.base_max_supply}. Xây thêm SUPPLY DEPOT (+8) hoặc HQ COMMAND CENTER (+10) để nâng trần dân số.
                    </p>
                  </div>
                </div>

                <div className="mt-3.5 p-3.5 rounded-xl border border-amber-500/40 bg-amber-950/20 text-xs md:text-sm text-amber-200 flex items-start gap-3">
                  <Zap className="w-5 h-5 text-amber-400 shrink-0 mt-0.5" />
                  <div className="leading-relaxed">
                    <span className="font-bold text-amber-300">Cơ chế Trạm Chuyển Hóa (ENERGY CONVERTER): </span>
                    Khi tích lũy Năng lượng vượt ngưỡng{' '}
                    <span className="text-cyan-300 font-bold">{ecoData.converter_threshold}⚡</span>, trạm sẽ tự động
                    đổi năng lượng dôi dư thành Khoáng sản Vàng theo tỉ lệ{' '}
                    <span className="text-emerald-400 font-bold">100⚡ ➔ {ecoData.converter_minerals_per_100_energy}💎</span>!
                  </div>
                </div>
              </div>

              {/* Bảng Phím tắt & Điều khiển */}
              <div>
                <h3 className="text-xs md:text-sm font-bold text-slate-200 uppercase tracking-wider mb-3 flex items-center gap-2">
                  <Crosshair className="w-4 h-4 text-cyan-400" /> Bảng Thao Tác Chuột & Phím Tắt:
                </h3>
                <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5 text-xs md:text-sm">
                  {[
                    { key: 'Kéo Chuột Trái', desc: 'Quét hộp (Box Selection) để chọn đồng loạt nhiều đơn vị quân.' },
                    { key: 'Chuột Phải', desc: 'Di chuyển / Tấn công mục tiêu / Gán thợ mỏ đào quặng / Đặt điểm tập kết Rally.' },
                    { key: 'Chuột Phải (Command Card)', desc: 'Hủy bớt đơn vị trong hàng đợi đang chờ và hoàn 100% tài nguyên.' },
                    { key: 'Phím A + Chuột Trái', desc: 'Chế độ Tấn công khi di chuyển (Attack-Move) - tự động giao tranh kẻ địch gặp trên đường.' },
                    { key: 'Phím F', desc: 'Chuyển đổi luân phiên 6 Đội hình chiến thuật (Line, Wedge, Box, Scatter, Circle, Column).' },
                    { key: 'Phím T', desc: 'Bật / Tắt sơ đồ Cây Công Nghệ (Tech Tree).' },
                    { key: 'Phím B', desc: 'Bật / Tắt bảng điều khiển Chế độ Tự Động (Auto-Play).' },
                    { key: 'Phím H / Click HUD', desc: 'Bật / Tắt bảng Cẩm Nang Hướng Dẫn Chơi Game này.' },
                    { key: 'Phím Space', desc: 'Tạm dừng (Pause) hoặc Tiếp tục diễn biến trận đấu.' },
                    { key: 'Phím + / - (hoặc HUD)', desc: 'Điều chỉnh tốc độ diễn biến trận đấu từ x1.0 đến x2.0.' },
                    { key: 'Phím ESC', desc: 'Mở Bảng Cài Đặt Game / Đóng cửa sổ đang mở / Hủy lệnh xây dựng.' },
                    { key: 'Phím F3 hoặc ~', desc: 'Bật / Tắt bảng giám sát hiệu năng thực tế (FPS, Sim Time ms, Render Time ms).' },
                    { key: 'Cuộn Chuột', desc: 'Phóng to / Thu nhỏ góc nhìn chiến trường (Zoom 0.5x - 2.0x).' },
                  ].map((item, idx) => (
                    <div key={idx} className="p-3 rounded-xl border border-slate-800 bg-slate-900/50 flex items-start gap-3">
                      <span className="px-2.5 py-1 rounded-lg bg-cyan-950 border border-cyan-800 text-cyan-300 font-mono font-bold shrink-0 text-xs">
                        {item.key}
                      </span>
                      <span className="text-slate-200 text-xs md:text-sm leading-snug">{item.desc}</span>
                    </div>
                  ))}
                </div>
              </div>

              {/* Bảng Tương khắc Sát thương & Kháng */}
              <div>
                <h3 className="text-xs md:text-sm font-bold text-slate-200 uppercase tracking-wider mb-3 flex items-center gap-2">
                  <Shield className="w-4 h-4 text-cyan-400" /> Cơ Chế 4 Hệ Sát Thương & Kháng (Resistances):
                </h3>
                <div className="grid grid-cols-2 md:grid-cols-4 gap-3 text-xs md:text-sm">
                  <div className="p-3.5 rounded-xl border border-slate-700 bg-slate-900/60">
                    <span className="text-amber-400 font-bold block mb-1 text-xs md:text-sm">⚔️ VẬT LÝ (Physical)</span>
                    <p className="text-xs text-slate-300 leading-relaxed">
                      Đòn đánh cơ bản từ súng trường, TURRET TOWER và cự thú. Bị giảm trừ trực tiếp bởi Kháng Vật Lý.
                    </p>
                  </div>
                  <div className="p-3.5 rounded-xl border border-cyan-700 bg-cyan-950/40">
                    <span className="text-cyan-400 font-bold block mb-1 text-xs md:text-sm">⚡ NĂNG LƯỢNG (Energy)</span>
                    <p className="text-xs text-slate-300 leading-relaxed">
                      Chùm tia plasma và laser xuyên thấu. Gây áp lực cực lớn lên các mục tiêu có giáp vật lý dày.
                    </p>
                  </div>
                  <div className="p-3.5 rounded-xl border border-orange-700 bg-orange-950/40">
                    <span className="text-orange-400 font-bold block mb-1 text-xs md:text-sm">💥 NỔ AOE (Explosive)</span>
                    <p className="text-xs text-slate-300 leading-relaxed">
                      Rocket và bọ nổ axit. Sát thương lan diện rộng, đặc biệt bọ nổ gây x2 sát thương lên nhà cửa!
                    </p>
                  </div>
                  <div className="p-3.5 rounded-xl border border-purple-700 bg-purple-950/40">
                    <span className="text-purple-400 font-bold block mb-1 text-xs md:text-sm">✨ MA THUẬT (Arcane)</span>
                    <p className="text-xs text-slate-300 leading-relaxed">
                      Phi kiếm và pháp trận hư không. Đặc tính: <span className="text-cyan-300 font-bold">Bỏ qua 50% Kháng Vật Lý</span> của nạn nhân!
                    </p>
                  </div>
                </div>
              </div>
            </div>
          )}

          {/* TAB 2: ĐƠN VỊ BINH CHỦNG */}
          {activeTab === 'units' && (
            <div className="space-y-4">
              {/* Bộ lọc nhánh + ô tìm kiếm nhanh */}
              <div className="flex flex-wrap items-center justify-between gap-3 pb-3 border-b border-slate-800">
                <div className="flex items-center gap-2 flex-wrap">
                  {[
                    { id: 'all', label: `Tất cả (${unitCounts.all})` },
                    { id: 'basic', label: `Cơ bản (${unitCounts.basic})` },
                    { id: 'science', label: `Khoa học (${unitCounts.science})` },
                    { id: 'magic', label: `Ma thuật (${unitCounts.magic})` },
                    { id: 'monster', label: `Quái vật (${unitCounts.monster})` },
                  ].map((f) => (
                    <button
                      key={f.id}
                      onClick={() => setUnitFilter(f.id as any)}
                      className={`px-3 py-1.5 rounded-xl text-xs font-mono font-bold transition-all cursor-pointer border ${
                        unitFilter === f.id
                          ? 'bg-cyan-950 border-cyan-400 text-cyan-300 shadow-[0_0_8px_rgba(0,229,255,0.25)]'
                          : 'bg-slate-900 border-slate-800 text-slate-400 hover:text-slate-200'
                      }`}
                    >
                      {f.label}
                    </button>
                  ))}
                </div>

                <div className="relative min-w-[220px] flex-1 max-w-xs">
                  <Search className="w-4 h-4 text-slate-500 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                  <input
                    type="text"
                    value={unitSearch}
                    onChange={(e) => setUnitSearch(e.target.value)}
                    placeholder="Tìm tên hoặc kỹ năng đơn vị..."
                    className="w-full pl-9 pr-3 py-1.5 rounded-xl bg-slate-900/90 border border-slate-700 text-xs text-slate-100 placeholder:text-slate-500 focus:outline-none focus:border-cyan-400"
                  />
                </div>
              </div>

              {/* Grid binh chủng */}
              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                {filteredUnits.map((u) => {
                  const cfg = unitsData[u.id];
                  const name = cfg?.name || u.fallbackName;
                  const desc = cfg?.description || u.fallbackDesc;
                  const hp = cfg?.hp ?? u.hp;
                  const speed = cfg?.speed ?? u.speed;
                  const range = cfg?.attack_range ?? u.range;
                  const dmg = cfg?.attack_damage ?? u.dmg;
                  const cd =
                    u.id === 'BroodQueen'
                      ? (gameConfig?.specialization?.brood_queen_spawn_interval ?? cfg?.attack_cooldown ?? u.cd)
                      : (cfg?.attack_cooldown ?? u.cd);
                  const minCost = cfg?.cost_minerals ?? u.minerals;
                  const enCost = cfg?.cost_energy ?? u.energy;
                  const trainTime = cfg?.training_time ?? u.time;
                  const res = cfg?.resistances ?? u.res;
                  const dmgMeta = damageTypeMeta[u.dmgType];
                  const isEvolvedOnly =
                    u.id === 'ForbiddenWarlock' ||
                    u.id === 'Sage' ||
                    u.id === 'SuperTitan' ||
                    u.id.startsWith('Swordmaster');

                  const dmgText =
                    u.id === 'VoidWarlock'
                      ? '10% HP/s'
                      : u.id === 'ForbiddenWarlock'
                      ? '50% + 10%/s'
                      : u.id === 'Sage'
                      ? '50% + 12%/s'
                      : u.id === 'BroodQueen'
                      ? 'Triệu hồi'
                      : `${dmg}`;

                  const rangeCdText =
                    u.id === 'BroodQueen'
                      ? `Đẻ bọ ${cd}s`
                      : `${range}px / ${cd}s`;

                  return (
                    <div
                      key={u.id}
                      className="p-4 rounded-xl border border-slate-800 bg-slate-950/75 hover:border-cyan-500/50 transition-all flex flex-col justify-between shadow-sm"
                    >
                      <div>
                        <div className="flex flex-wrap items-center justify-between gap-2 mb-2">
                          <div className="flex items-center gap-2 flex-wrap">
                            <span className="text-[11px] font-mono font-bold text-cyan-400 uppercase tracking-wider">
                              {u.categoryName}
                            </span>
                            {dmgMeta && (
                              <span className={`text-[11px] font-mono font-bold px-2 py-0.5 rounded border ${dmgMeta.badgeClass}`}>
                                {dmgMeta.label}
                              </span>
                            )}
                          </div>
                          <span className="text-xs font-mono text-amber-300 font-bold bg-amber-950/40 border border-amber-900/60 px-2.5 py-0.5 rounded-lg">
                            {isEvolvedOnly ? 'Tiến hóa / Biến dị' : `${minCost}💎${enCost > 0 ? ` ${enCost}⚡` : ''} • ${trainTime}s`}
                          </span>
                        </div>

                        <h4 className="text-base md:text-lg font-black text-white mb-1">{name}</h4>
                        <p className="text-xs md:text-sm text-slate-300 mb-3 leading-relaxed">{desc}</p>

                        <div className="text-xs md:text-[13px] text-cyan-100 bg-cyan-950/40 px-3 py-2 rounded-lg border border-cyan-800/50 mb-3.5 leading-relaxed">
                          <span className="font-bold text-cyan-300">⚡ Đặc tính: </span>
                          {u.special}
                        </div>
                      </div>

                      <div className="space-y-2.5">
                        {/* Chỉ số chiến đấu */}
                        <div className="grid grid-cols-4 gap-2 text-xs font-mono text-center bg-slate-900/90 p-2.5 rounded-lg border border-slate-800">
                          <div>
                            <span className="text-slate-400 block text-[11px] font-sans font-bold">MÁU</span>
                            <span className="text-emerald-400 font-black">{hp} HP</span>
                          </div>
                          <div>
                            <span className="text-slate-400 block text-[11px] font-sans font-bold">SÁT THƯƠNG</span>
                            <span className="text-rose-400 font-black">{dmgText}</span>
                          </div>
                          <div>
                            <span className="text-slate-400 block text-[11px] font-sans font-bold">TẦM / HỒI</span>
                            <span className="text-sky-300 font-black">{rangeCdText}</span>
                          </div>
                          <div>
                            <span className="text-slate-400 block text-[11px] font-sans font-bold">TỐC ĐỘ</span>
                            <span className="text-amber-300 font-black">{speed}</span>
                          </div>
                        </div>

                        {/* Kháng 4 hệ */}
                        <div className="grid grid-cols-4 gap-1.5 text-[11px] font-mono text-center pt-1">
                          <span className="px-1.5 py-1 rounded bg-slate-900/70 text-amber-300 border border-slate-800">
                            V.Lý {Math.round(res.physical * 100)}%
                          </span>
                          <span className="px-1.5 py-1 rounded bg-slate-900/70 text-cyan-300 border border-slate-800">
                            N.Lượng {Math.round(res.energy * 100)}%
                          </span>
                          <span className="px-1.5 py-1 rounded bg-slate-900/70 text-orange-300 border border-slate-800">
                            Nổ {Math.round(res.explosive * 100)}%
                          </span>
                          <span className="px-1.5 py-1 rounded bg-slate-900/70 text-purple-300 border border-slate-800">
                            M.Thuật {Math.round(res.arcane * 100)}%
                          </span>
                        </div>

                        {u.reqTech && (
                          <div className="text-xs text-amber-300 font-mono pt-0.5">
                            * Yêu cầu: <span className="font-bold">{u.reqTech}</span>
                          </div>
                        )}
                      </div>
                    </div>
                  );
                })}
              </div>

              {filteredUnits.length === 0 && (
                <div className="p-8 text-center rounded-xl border border-slate-800 bg-slate-900/40 text-slate-400 text-sm">
                  Không tìm thấy đơn vị nào phù hợp với &ldquo;{unitSearch}&rdquo;.
                </div>
              )}
            </div>
          )}

          {/* TAB 3: CÔNG TRÌNH CĂN CỨ */}
          {activeTab === 'buildings' && (
            <div className="space-y-6">
              {[
                {
                  title: `🏗️ Hạ Tầng Căn Cứ (${staticBuildings.length})`,
                  subtitle: 'Công trình cố định mở rộng lãnh thổ, sản xuất năng lượng, dân số và phòng thủ.',
                  items: staticBuildings,
                  isMobileGroup: false,
                },
                {
                  title: `🚀 Công Trình Cơ Động Chuyên Hóa (${mobileBuildings.length})`,
                  subtitle: 'Mở khóa sau khi chọn hướng Khoa Học (19/19 Tech). Có thể di chuyển & tấn công, Territory = 0.',
                  items: mobileBuildings,
                  isMobileGroup: true,
                },
              ].map((group) => (
                <div key={group.title} className="space-y-3">
                  <div className="flex flex-wrap items-baseline justify-between gap-2 pb-2 border-b border-slate-800">
                    <h3 className="text-sm md:text-base font-black font-mono text-cyan-300">{group.title}</h3>
                    <span className="text-xs text-slate-400">{group.subtitle}</span>
                  </div>

                  <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                    {group.items.map((b) => {
                      const cfg = buildingsData[b.id];
                      const name = cfg?.name || b.fallbackName;
                      const desc = cfg?.description || b.fallbackDesc;
                      const hp = cfg?.hp ?? b.hp;
                      const minCost = cfg?.cost_minerals ?? b.minerals;
                      const enCost = cfg?.cost_energy ?? b.energy;
                      const buildTime = cfg?.build_time ?? b.time;
                      const res = cfg?.resistances ?? b.res;

                      return (
                        <div
                          key={b.id}
                          className="p-4 rounded-xl border border-slate-800 bg-slate-950/75 hover:border-cyan-500/50 transition-all flex flex-col justify-between shadow-sm"
                        >
                          <div>
                            <div className="flex items-center justify-between gap-2 mb-2">
                              <div className="flex items-center gap-2 flex-wrap">
                                <span className="text-base md:text-lg font-black text-cyan-300">{name}</span>
                                {group.isMobileGroup && (
                                  <span className="text-[10px] font-mono font-bold px-2 py-0.5 rounded bg-cyan-950 text-cyan-300 border border-cyan-600/60">
                                    DI ĐỘNG • TERRITORY 0
                                  </span>
                                )}
                              </div>
                              <span className="text-xs font-mono text-amber-300 font-bold bg-amber-950/40 border border-amber-900/60 px-2.5 py-0.5 rounded-lg shrink-0">
                                {minCost}💎{enCost > 0 ? ` ${enCost}⚡` : ''} • {buildTime}s
                              </span>
                            </div>
                            <p className="text-xs md:text-sm text-slate-300 mb-3.5 leading-relaxed">{desc}</p>
                          </div>

                          <div className="space-y-2.5">
                            <div className="p-3 rounded-lg bg-slate-900/90 border border-slate-800 text-xs space-y-1.5 font-mono">
                              <div className="flex items-center justify-between">
                                <span className="text-slate-400">Độ bền &amp; Kích thước:</span>
                                <span className="text-emerald-400 font-black">
                                  {hp} HP <span className="text-slate-400 font-normal">({b.width}×{b.height}px)</span>
                                </span>
                              </div>
                              {b.supply > 0 && (
                                <div className="flex items-center justify-between">
                                  <span className="text-slate-400">Hỗ trợ dân số:</span>
                                  <span className="text-cyan-400 font-bold">+{b.supply} Supply</span>
                                </div>
                              )}
                              {b.energyRate > 0 && (
                                <div className="flex items-center justify-between">
                                  <span className="text-slate-400">Sản lượng năng lượng:</span>
                                  <span className="text-purple-400 font-bold">+{b.energyRate}⚡ / giây</span>
                                </div>
                              )}
                              <div className="flex items-start justify-between gap-3">
                                <span className="text-slate-400 shrink-0">Hệ thống vũ khí:</span>
                                <span className="text-rose-300 font-semibold text-right">{b.weapon}</span>
                              </div>
                            </div>

                            <div className="grid grid-cols-4 gap-1.5 text-[11px] font-mono text-center">
                              <span className="px-1.5 py-1 rounded bg-slate-900/70 text-amber-300 border border-slate-800">
                                V.Lý {Math.round(res.physical * 100)}%
                              </span>
                              <span className="px-1.5 py-1 rounded bg-slate-900/70 text-cyan-300 border border-slate-800">
                                N.Lượng {Math.round(res.energy * 100)}%
                              </span>
                              <span className="px-1.5 py-1 rounded bg-slate-900/70 text-orange-300 border border-slate-800">
                                Nổ {Math.round(res.explosive * 100)}%
                              </span>
                              <span className="px-1.5 py-1 rounded bg-slate-900/70 text-purple-300 border border-slate-800">
                                M.Thuật {Math.round(res.arcane * 100)}%
                              </span>
                            </div>
                          </div>
                        </div>
                      );
                    })}
                  </div>
                </div>
              ))}
            </div>
          )}

          {/* TAB 4: CÂY CÔNG NGHỆ */}
          {activeTab === 'techtree' && (
            <div className="space-y-6">
              {/* Lộ trình tiến hóa 3 giai đoạn */}
              <div className="grid grid-cols-1 md:grid-cols-3 gap-3 text-xs md:text-sm">
                <div className="p-3.5 rounded-xl border border-sky-700/60 bg-sky-950/25">
                  <div className="font-mono font-bold text-sky-300 mb-1">1. 19 Công Nghệ Bắt Buộc</div>
                  <p className="text-xs text-slate-300 leading-relaxed">
                    Chia thành 4 nhánh (Khoa Học, Ma Thuật, Quái Vật, Hậu Cần). Có thể nghiên cứu song song 4 nhánh khác nhau cùng lúc.
                  </p>
                </div>
                <div className="p-3.5 rounded-xl border border-amber-500/60 bg-amber-950/25">
                  <div className="font-mono font-bold text-amber-300 mb-1">2. Chọn 1/3 Chuyên Hóa</div>
                  <p className="text-xs text-slate-300 leading-relaxed">
                    Đủ <span className="font-bold text-amber-200">19/19 tech</span> sẽ mở khóa tab <span className="font-mono text-amber-300">MỞ RỘNG</span>. Chọn duy nhất 1 hướng (2 hướng kia khóa vĩnh viễn).
                  </p>
                </div>
                <div className="p-3.5 rounded-xl border border-emerald-600/60 bg-emerald-950/25">
                  <div className="font-mono font-bold text-emerald-300 mb-1">3. {extendedTechs.length} Nâng Cấp Mở Rộng</div>
                  <p className="text-xs text-slate-300 leading-relaxed">
                    Cường hóa chuyên sâu cho Chiến Hạm, Cấm Chú Pháp Sư, Kiếm Tiên (Nguyên Anh/Hóa Thần/Độ Kiếp), Siêu Titan &amp; Bọ Nữ Hoàng.
                  </p>
                </div>
              </div>

              {/* Phần A: 4 Nhánh Bắt Buộc (19 Tech) */}
              <div>
                <h3 className="text-sm font-mono font-black text-cyan-300 uppercase tracking-wider mb-3">
                  A. 4 Nhánh Công Nghệ Bắt Buộc ({baseTechs.length} Nâng Cấp)
                </h3>
                <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                  {[
                    {
                      key: 'science',
                      title: '1. NHÁNH KHOA HỌC (SCIENCE)',
                      border: 'border-cyan-800/60 bg-cyan-950/20',
                      titleColor: 'text-cyan-300',
                      nameColor: 'text-cyan-400',
                      icon: <Zap className="w-4 h-4 text-cyan-400" />,
                    },
                    {
                      key: 'magic',
                      title: '2. NHÁNH MA THUẬT (MAGIC)',
                      border: 'border-purple-800/60 bg-purple-950/20',
                      titleColor: 'text-purple-300',
                      nameColor: 'text-purple-400',
                      icon: <Sparkles className="w-4 h-4 text-purple-400" />,
                    },
                    {
                      key: 'monster',
                      title: '3. NHÁNH QUÁI VẬT (MONSTER)',
                      border: 'border-emerald-800/60 bg-emerald-950/20',
                      titleColor: 'text-emerald-300',
                      nameColor: 'text-emerald-400',
                      icon: <Flame className="w-4 h-4 text-emerald-400" />,
                    },
                    {
                      key: 'logistics',
                      title: '4. HẬU CẦN & VŨ TRANG (LOGISTICS)',
                      border: 'border-amber-800/60 bg-amber-950/20',
                      titleColor: 'text-amber-300',
                      nameColor: 'text-amber-400',
                      icon: <Gem className="w-4 h-4 text-amber-400" />,
                    },
                  ].map((branch) => {
                    const items = baseTechs.filter((t) => t.majorBranch === branch.key);
                    return (
                      <div key={branch.key} className={`p-4 rounded-xl border ${branch.border}`}>
                        <h4 className={`text-sm font-mono font-bold ${branch.titleColor} mb-3 flex items-center justify-between`}>
                          <span className="flex items-center gap-2">
                            {branch.icon} {branch.title}
                          </span>
                          <span className="text-xs text-slate-400">{items.length} tech</span>
                        </h4>
                        <ul className="space-y-2 text-xs md:text-[13px] text-slate-200">
                          {items.map((t) => (
                            <li key={t.id} className="p-2.5 rounded-lg bg-slate-900/75 border border-slate-800/90 leading-relaxed">
                              <div className="flex items-center justify-between gap-2 mb-0.5">
                                <span className={`font-bold ${branch.nameColor}`}>{t.name}</span>
                                <span className="text-[11px] font-mono text-slate-400 shrink-0">
                                  {t.minerals}💎 {t.energy}⚡ • {t.time}s
                                </span>
                              </div>
                              <p className="text-slate-300 text-xs">{t.desc}</p>
                            </li>
                          ))}
                        </ul>
                      </div>
                    );
                  })}
                </div>
              </div>

              {/* Phần B: Bảng Mở Rộng & Chuyên Hóa (14 Tech) */}
              <div>
                <div className="flex flex-wrap items-center justify-between gap-2 mb-3">
                  <h3 className="text-sm font-mono font-black text-amber-300 uppercase tracking-wider flex items-center gap-2">
                    <Lock className="w-4 h-4 text-amber-400" /> B. Bảng Mở Rộng Sau Chuyên Hóa ({extendedTechs.length} Nâng Cấp)
                  </h3>
                  <span className="text-xs text-slate-400">
                    Mở khóa trong tab <span className="font-mono text-amber-300 font-bold">MỞ RỘNG</span> của Cây Công Nghệ [T]
                  </span>
                </div>

                <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
                  {[
                    {
                      spec: 'science' as const,
                      title: '🔬 HƯỚNG KHOA HỌC',
                      summary: 'Chiến Hạm (tự sinh 2 Vanguard + 2 Laser + 2 Rocket trong giới hạn Supply) & Xe Pháo Lazer.',
                      border: 'border-cyan-700/60 bg-cyan-950/15',
                      titleColor: 'text-cyan-300',
                    },
                    {
                      spec: 'magic' as const,
                      title: '🔮 HƯỚNG MA THUẬT',
                      summary: 'Cấm Chú Pháp Sư & Hiền Giả + Kiếm Tiên tu vi (8/9/10 kiếm, 30%/40%/50% tỉ lệ thu hồi kiếm khí đánh tiếp).',
                      border: 'border-purple-700/60 bg-purple-950/15',
                      titleColor: 'text-purple-300',
                    },
                    {
                      spec: 'monster' as const,
                      title: '🧬 HƯỚNG QUÁI VẬT',
                      summary: 'Siêu Titan (nhận tối đa 5% MaxHP/đòn, chấn động AoE) & Bọ Nữ Hoàng (đẻ bọ mỗi 12s trong giới hạn Supply).',
                      border: 'border-amber-700/60 bg-amber-950/15',
                      titleColor: 'text-amber-300',
                    },
                  ].map((group) => {
                    const items = extendedTechs.filter((t) => t.requiredSpecialization === group.spec);
                    return (
                      <div key={group.spec} className={`p-4 rounded-xl border ${group.border} flex flex-col gap-3`}>
                        <div className="pb-2.5 border-b border-slate-700/80">
                          <h4 className={`text-sm font-mono font-black ${group.titleColor} flex items-center justify-between`}>
                            <span>{group.title}</span>
                            <span className="text-[11px] text-slate-400">{items.length} tech</span>
                          </h4>
                          <p className="text-xs text-slate-300 mt-1 leading-relaxed">{group.summary}</p>
                        </div>
                        <ul className="space-y-2 text-xs">
                          {items.map((t) => (
                            <li key={t.id} className="p-2.5 rounded-lg bg-slate-900/80 border border-slate-800 leading-relaxed">
                              <div className="flex items-center justify-between gap-2 mb-0.5">
                                <span className={`font-bold ${group.titleColor}`}>{t.name}</span>
                                <span className="text-[11px] font-mono text-slate-400 shrink-0">
                                  {t.minerals}💎 {t.energy}⚡
                                </span>
                              </div>
                              <p className="text-slate-300">{t.desc}</p>
                            </li>
                          ))}
                        </ul>
                      </div>
                    );
                  })}
                </div>
              </div>
            </div>
          )}

          {/* TAB 5: TỰ ĐỘNG HÓA AUTO-PLAY */}
          {activeTab === 'autoplay' && (
            <div className="space-y-5">
              <div className="p-4 rounded-xl border border-emerald-800/60 bg-emerald-950/20">
                <h4 className="text-sm md:text-base font-bold text-emerald-300 mb-2 flex items-center gap-2 font-mono">
                  <Bot className="w-5 h-5 text-emerald-400" /> CƠ CHẾ LẬP TRÌNH TỰ ĐỘNG (AUTO-PLAY BOT):
                </h4>
                <p className="text-xs md:text-sm text-slate-200 leading-relaxed">
                  Hệ thống Auto-Play cho phép bạn tự thiết lập chiến lược vĩ mô để máy tự vận hành thay cho các thao tác lặp lại.
                  Bao gồm 2 vòng lặp cốt lõi: <span className="text-cyan-300 font-bold">Vòng Lặp Sản Xuất</span> (kinh tế, nhà cửa, lính, công nghệ)
                  và <span className="text-rose-400 font-bold">Vòng Lặp Quân Sự</span> (tự gom quân và mở đợt tổng tấn công khi đạt đủ lực lượng).
                </p>
              </div>

              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                <div className="p-4 rounded-xl border border-slate-800 bg-slate-950/60">
                  <h5 className="text-xs md:text-sm font-mono font-bold text-cyan-300 uppercase mb-2 flex items-center gap-2">
                    <Layers className="w-4 h-4 text-cyan-400" /> 1. Thẻ Nhiệm Vụ (Action Cards):
                  </h5>
                  <p className="text-xs md:text-sm text-slate-200 leading-relaxed mb-3">
                    Mỗi thẻ nhiệm vụ hoạt động theo nguyên lý: <span className="text-amber-300 font-bold">ĐIỀU KIỆN (If) ➔ HÀNH ĐỘNG (Then)</span>.
                  </p>
                  <ul className="text-xs md:text-sm text-slate-300 space-y-2 list-disc pl-4 leading-relaxed">
                    <li>Nếu số lượng ENGINEER // WORKER &lt; 7 ➔ Huấn luyện thêm ENGINEER // WORKER.</li>
                    <li>Nếu sắp kẹt dân số (Supply Near Cap) ➔ Xây SUPPLY DEPOT.</li>
                    <li>Nếu Khoáng sản &gt; 150 ➔ Huấn luyện binh lính tấn công.</li>
                    <li>Nếu Quân đoàn chiến đấu &gt; 40 đơn vị ➔ Phát động hành quân tổng tiến công!</li>
                  </ul>
                </div>

                <div className="p-4 rounded-xl border border-slate-800 bg-slate-950/60">
                  <h5 className="text-xs md:text-sm font-mono font-bold text-amber-300 uppercase mb-2 flex items-center gap-2">
                    <Shield className="w-4 h-4 text-amber-400" /> 2. Tuyến Phòng Thủ TURRET TOWER (Defense Line):
                  </h5>
                  <p className="text-xs md:text-sm text-slate-200 leading-relaxed mb-3">
                    Trong bảng Auto-Play, bạn có thể thiết lập tọa độ đường kẻ nối 2 điểm A và B bảo vệ lối vào căn cứ.
                  </p>
                  <p className="text-xs md:text-sm text-slate-300 leading-relaxed">
                    Bot sẽ tự động tính toán khoảng cách và xây dựng hàng rào TURRET TOWER trải dài dọc tuyến rào chắn này,
                    ngăn chặn hữu hiệu các đợt càn quét bất ngờ từ AI đối thủ!
                  </p>
                </div>
              </div>

              <div className="p-4 rounded-xl border border-amber-500/40 bg-amber-950/15 text-xs md:text-sm text-slate-200 leading-relaxed space-y-2">
                <div>
                  <span className="font-bold text-amber-300 font-mono">⭐ Hàng Đợi Công Nghệ Ưu Tiên &amp; Bảng Mở Rộng: </span>
                  Trong Cây Công Nghệ <span className="font-mono text-cyan-300 font-bold">[T]</span>, đánh dấu <span className="text-amber-300 font-bold">⭐ ƯU TIÊN</span> để thẻ Auto ưu tiên nâng đúng thứ tự bạn muốn.
                </div>
                <p className="text-xs text-slate-300">
                  • Phải đánh dấu ưu tiên (hoặc đã mở khóa) xong toàn bộ <strong>19/19 công nghệ bắt buộc</strong> thì mới có thể chọn <strong>⭐ Ưu tiên</strong> trước cho các thẻ trong tab <span className="font-mono text-amber-300">MỞ RỘNG</span>.<br />
                  • Khi đủ 19/19 Tech, Auto-Play sẽ tự chọn hướng chuyên hóa theo cài đặt <span className="font-mono text-cyan-300">Hướng Chuyên Hóa Ưu Tiên</span> (hoặc tự suy ra từ thẻ mở rộng bạn đã gắn sao) rồi tiếp tục nâng các công nghệ mở rộng.
                </p>
              </div>
            </div>
          )}

          {/* TAB 6: ĐA PHE & 8 NGƯỜI CHƠI */}
          {activeTab === 'presets' && (
            <div className="space-y-5">
              <div className="p-4 rounded-xl border border-cyan-800/60 bg-cyan-950/20">
                <h4 className="text-sm md:text-base font-bold text-cyan-300 mb-2 flex items-center gap-2">
                  <Swords className="w-5 h-5 text-cyan-400" /> CHIẾN TRƯỜNG ĐA PHE TỐI ĐA 8 NGƯỜI CHƠI:
                </h4>
                <p className="text-xs md:text-sm text-slate-200 leading-relaxed">
                  Bản đồ mở rộng quy mô lớn <span className="text-cyan-300 font-bold">4800 x 4800</span> chia đều 8 vị trí xuất phát.
                  Bạn có thể linh hoạt thiết lập các kịch bản đối kháng hoặc chia phe tùy ý ngay tại Menu chính trước khi xuất quân!
                </p>
              </div>

              <div className="grid grid-cols-2 md:grid-cols-3 gap-3.5 text-xs md:text-sm">
                {[
                  { label: '1 vs 1 (Đối đầu)', desc: 'Chỉ Huy vs 1 AI Địch ngẫu nhiên.' },
                  { label: '2 vs 2 (Song đấu)', desc: 'Bạn + 1 AI Đồng Minh đấu 2 AI Địch.' },
                  { label: '3 vs 3 (Chiến đoàn)', desc: 'Liên quân 3 người giáp chiến 3 kẻ thù.' },
                  { label: '4 vs 4 (Đại chiến 8P)', desc: 'Đại chiến quy mô tối đa 8 người chia làm 2 phe lớn.' },
                  { label: '2v2v2 (Tam giác phe)', desc: 'Chiến tranh 3 thế lực chia đều 3 góc bàn cờ.' },
                  { label: '8-FFA (Hỗn chiến 8 phe)', desc: 'Tất cả 8 người chơi đều là đối thủ của nhau!' },
                ].map((p, i) => (
                  <div key={i} className="p-3.5 rounded-xl border border-slate-800 bg-slate-900/60">
                    <span className="font-bold text-cyan-400 block mb-1 text-sm md:text-base">{p.label}</span>
                    <p className="text-xs md:text-sm text-slate-300 leading-relaxed">{p.desc}</p>
                  </div>
                ))}
              </div>

              <div className="p-4 rounded-xl border border-slate-800 bg-slate-900/50 text-xs md:text-sm text-slate-200 leading-relaxed">
                <span className="font-bold text-amber-400">🎨 Màu sắc nhận diện: </span>
                Mỗi slot có màu sắc đại diện riêng (Slot 1 bạn luôn là Cyan Neon #00e5ff, Slot 2 Đỏ Crimson, Slot 3 Tím Arcane,...).
                Minimap và đơn vị trên chiến trường sẽ hiển thị màu sắc tương ứng theo phe để bạn dễ dàng nắm bắt tình hình mặt trận!
              </div>
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="px-6 py-4 border-t border-slate-800 bg-slate-950 flex flex-wrap items-center justify-between gap-3 shrink-0">
          <div className="flex items-center gap-4 text-xs md:text-sm text-slate-400 font-mono">
            {isInGame && (
              <span className="flex items-center gap-2">
                <span
                  className={`w-2.5 h-2.5 rounded-full ${
                    autoPause ? 'bg-cyan-400 animate-pulse' : 'bg-emerald-400 animate-ping'
                  }`}
                />
                <span className={autoPause ? 'text-cyan-300 font-semibold' : 'text-emerald-300 font-semibold'}>
                  {autoPause
                    ? 'Trận đấu đang tạm dừng (Chiến trường đóng băng)'
                    : 'Trận đấu đang tiếp tục (Cập nhật thời gian thực)'}
                </span>
              </span>
            )}
            <span className="text-slate-500">
              Phím tắt mở nhanh: <span className="text-cyan-400 font-bold">[H]</span> hoặc click nút GUIDE trên HUD
            </span>
          </div>
          <button
            onClick={onClose}
            className="px-6 py-2.5 rounded-xl bg-cyan-600 hover:bg-cyan-500 text-white font-bold text-xs md:text-sm transition-colors cursor-pointer shadow-md"
          >
            ĐÃ HIỂU // ĐÓNG
          </button>
        </div>
      </div>
    </div>
  );
};
