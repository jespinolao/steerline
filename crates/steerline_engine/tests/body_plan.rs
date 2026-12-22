//! A unit's body plan (`Unit::body`): the swept path of a body that is not a
//! rectangle, and the vehicles that keep the rectangle.

use steerline_engine::kinematics::simulate;
use steerline_engine::library::builtin;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::{sweep, Sweep};
use steerline_engine::Vehicle;

/// The same probe for every vehicle: a straight approach, a left turn at
/// 1,3 times its smallest radius, a wider right turn and a straight exit.
fn probe(v: &Vehicle) -> Path {
    let r = v.min_front_axle_radius();
    Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![
            Segment::Straight { length: 8.0 },
            Segment::Arc {
                radius: 1.3 * r,
                sweep: 100f64.to_radians(),
            },
            Segment::Arc {
                radius: 2.0 * r,
                sweep: -60f64.to_radians(),
            },
            Segment::Straight { length: 6.0 },
        ],
    }
}

/// What is compared of a swept path: the number of rings and vertices of its
/// exact outline, their area and perimeter, and the sums of the coordinates
/// of its side envelopes, wheel traces and drawn outlines.
fn fingerprint(sw: &Sweep) -> [f64; 8] {
    let mut area = 0.0;
    let mut perimeter = 0.0;
    let mut vertices = 0;
    for ring in &sw.body {
        vertices += ring.len();
        for (i, a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            area += (a.0 * b.1 - b.0 * a.1) / 2.0;
            perimeter += (b.0 - a.0).hypot(b.1 - a.1);
        }
    }
    let sum = |points: &mut dyn Iterator<Item = &(f64, f64)>| -> (f64, f64) {
        points.fold((0.0, 0.0), |(x, y), p| (x + p.0, y + p.1))
    };
    let sides = sum(&mut sw.body_left.iter().chain(&sw.body_right));
    let wheels = sum(&mut sw.wheels.iter().flatten());
    let outlines = sum(&mut sw.frames.iter().flatten());
    [
        sw.body.len() as f64,
        vertices as f64,
        area,
        perimeter,
        sides.0 + 2.0 * sides.1,
        wheels.0 + 2.0 * wheels.1,
        outlines.0 + 2.0 * outlines.1,
        (sw.body_left.len() + sw.body_right.len()) as f64,
    ]
}

fn swept(v: &Vehicle) -> Sweep {
    sweep(v, &simulate(v, &probe(v), 0.05), 5.0)
}

/// The fingerprint of every library vehicle but the Kalmar on `probe`, as
/// the engine swept it before body plans (4aafaf8, the base of this change),
/// but the forklift: the other vehicle that steers only its rear axle, it is
/// frozen as it sweeps since the rear-only kinematics stopped ringing (see
/// its entry). The 25 manufacturer vehicles whose turning circle moved to
/// the centre of the tyre on 2026-11-30 (the Toyotas, the Ford F-150, the
/// Fuso Rosas, the Hinos, the Iveco Dailys, the Unimog, the Yutongs and the
/// O 500 U) are frozen as they sweep since, and so are the vehicles whose
/// official sources changed the same day: the Arocs mixer (its length), the
/// Kenworth T880 of the lowboy (its turning radius), the Marcopolo Paradiso
/// (its axles), the O 500 U (its chassis sheet) and the Rosenbauer L32A-XS
/// (its length and its basket). The O 500 U is frozen again since its
/// steering angle gained a sixth decimal on 2026-12-02 (0.64982 to
/// 0.649824). Of the Cat 320, the Linde H25D, the Bobcat S650 and the Cat
/// 140, only the side envelopes are frozen again, on 2026-12-22: since then a
/// long union between two poses is split along the reference line (`join`, in
/// `src/sweep.rs`), and they leave out far less of the exact outline, up to
/// 0,55 m on the Bobcat where it was 3,95 m.
#[rustfmt::skip]
const BEFORE: [(&str, [f64; 8]); 69] = [
    ("yutong-e12", [1.0, 2046.0, 243.58048934682043, 137.13251188602558, 173689.91646232145, 172408.80679880804, 1948.6145681467733, 4087.0]),
    ("yutong-e9", [1.0, 1671.0, 176.3111201788414, 113.28322577977613, 118776.63676129385, 123988.40673345774, 1631.2034600938432, 3331.0]),
    ("mercedes-benz-o500u", [1.0, 2158.0, 244.32121766760497, 142.01457174431377, 194654.38028508064, 194667.66866765427, 2339.9340967931607, 4307.0]),
    ("redevu-auto-468", [1.0, 2890.0, 98.61820399228066, 99.4519424718282, 148924.03752612218, 219442.49258125603, 1388.7017417879906, 4143.0]),
    ("redevu-auto-579", [1.0, 2191.0, 119.76960271508085, 98.91555726449468, 116259.19869862363, 154522.2349283396, 1334.6931444086506, 3504.0]),
    ("redevu-bus-interurbano", [1.0, 2568.0, 300.53399686593673, 164.7429832224466, 276762.2969223249, 283610.31432287634, 3212.9318373735714, 5031.0]),
    ("redevu-camion-2-ejes", [1.0, 2395.0, 233.73975019078117, 150.78106453222702, 246083.2387471393, 256472.04860132159, 2801.6262534441757, 4702.0]),
    ("redevu-bus-clase-a", [1.0, 2388.0, 225.95769079575683, 145.7036825894749, 209788.13579950776, 220605.49001403188, 2646.628954737897, 4536.0]),
    ("redevu-bus-clase-b", [1.0, 2608.0, 314.49949250445377, 167.26849399705563, 268524.4196962722, 279221.95436748606, 3097.608122903901, 5050.0]),
    ("redevu-bus-articulado-clase-c", [1.0, 2324.0, 301.9297104874244, 163.13328939746273, 207102.28194691477, 298642.5067329693, 4730.462432127504, 4636.0]),
    ("aashto-wb-12", [1.0, 3139.0, 260.2668481947373, 153.200770118273, 216385.74150685663, 424173.1110557247, 5252.009708790221, 4652.0]),
    ("aashto-wb-19", [1.0, 2627.0, 388.8040042136586, 178.90080457428334, 239028.8588271403, 366861.12945166323, 5628.629823135336, 4835.0]),
    ("aashto-wb-20", [1.0, 2600.0, 409.9165558390032, 181.04527215263013, 233700.55629707754, 360762.40516043414, 5569.451093634734, 4839.0]),
    ("aashto-wb-20d", [1.0, 3942.0, 336.44850455502507, 181.78592609508064, 270739.5567242386, 857999.345670019, 10492.657426009457, 5788.0]),
    ("redevu-tracto-semirremolque", [1.0, 2630.0, 328.8757472661483, 171.09159944948817, 241009.51360567473, 383379.1069467219, 5887.649431949514, 4729.0]),
    ("aashto-bus-12", [1.0, 2409.0, 285.4734142881608, 156.91103766406056, 239367.78206588828, 247669.9332413944, 2710.378564338836, 4727.0]),
    ("aashto-su-12", [1.0, 3001.0, 297.33151397023767, 181.31027996890583, 353979.84333521686, 371395.6962088919, 4176.232746696561, 5730.0]),
    ("dg2018-b2", [1.0, 2450.0, 307.6763864419057, 161.32452392767019, 250082.40189289383, 256478.33065058204, 3165.943020990635, 4823.0]),
    ("dg2018-b3-1", [1.0, 2726.0, 315.3557281982242, 170.40029732118032, 289742.91433967324, 291914.97144452133, 3147.1295330979888, 5281.0]),
    ("dg2018-t2s1", [1.0, 2530.0, 391.0670415347605, 178.13862245805495, 238499.6823013238, 368882.1349629571, 5681.3278407557955, 4797.0]),
    ("dg2018-t3s3", [1.0, 2723.0, 378.0765040650106, 178.28771271630484, 242237.6961597215, 376091.2184295149, 5742.19962071006, 4861.0]),
    ("ficha-automovil-toyota-auris", [1.0, 2080.0, 78.97702350554428, 79.29253910094117, 80291.81666263833, 125673.82418553042, 819.8165345830821, 2980.0]),
    ("ficha-automovil-toyota-aygo-x", [1.0, 2009.0, 71.11016317532598, 73.8545708522531, 70313.05885232403, 116374.358444035, 811.9882275567973, 2801.0]),
    ("ficha-automovil-toyota-corolla-hatch-2023", [1.0, 2055.0, 80.99250499733836, 79.72115639151835, 79814.60388747815, 123754.6347373013, 818.3970644809235, 2968.0]),
    ("ficha-automovil-toyota-corolla-touring-2023", [1.0, 2050.0, 81.92625532489424, 80.30415289128696, 78998.57672890666, 121089.36889027635, 810.8555102545297, 2966.0]),
    ("ficha-automovil-toyota-gt86-2017", [1.0, 2207.0, 80.75548635316983, 81.05214272345226, 86258.61026985457, 134665.2694505327, 822.2929610216374, 3115.0]),
    ("ficha-automovil-toyota-prius-2021", [1.0, 1999.0, 79.86967226730431, 79.20922030949886, 76474.34209164756, 117555.7766689577, 812.1458503026199, 2900.0]),
    ("ficha-automovil-toyota-yaris-2022", [1.0, 2099.0, 76.97686483593188, 78.67956870616653, 80486.26015951912, 127962.93108969362, 822.1023650414494, 2979.0]),
    ("ficha-bicicleta", [1.0, 2481.0, 19.219746189562336, 47.28810745072193, 30478.98383446861, 105924.95208021726, 400.23865114024863, 1917.0]),
    ("ficha-bus-fuso-rosa-lwb-standard", [1.0, 1681.0, 131.58974698602157, 103.0145625350798, 99100.25722109008, 112568.88738440888, 1270.6214931203276, 3125.0]),
    ("ficha-bus-fuso-rosa-swb-22", [1.0, 1718.0, 117.34520963379634, 94.71448137453281, 86658.95107064879, 106667.38377305123, 1006.6501135196044, 2983.0]),
    ("ficha-bus-marcopolo-paradiso-1800dd", [1.0, 2494.0, 329.4177865709197, 165.17128372321454, 251111.7311402526, 254809.8604403452, 3109.700626263252, 4907.0]),
    ("ficha-camion-hino-300-616-tolva-2525", [1.0, 2120.0, 81.88604099075131, 77.80228519699119, 74645.51823939971, 117242.33904377036, 801.3223403705638, 2950.0]),
    ("ficha-camion-hino-300-717-tolva", [1.0, 1745.0, 108.41966012575301, 87.53809938647325, 79724.72482792837, 107046.54253859067, 1036.0086431434574, 2864.0]),
    ("ficha-camion-mixer-arocs-3236", [1.0, 2253.0, 228.20843032733666, 143.35293921223828, 212377.50845970892, 219005.2245821444, 2354.814235576357, 4431.0]),
    ("ficha-camion-recolector-econic-faun", [1.0, 2291.0, 188.56561468213667, 118.8290843669243, 139913.95287054492, 162816.64008634345, 1555.7953663050725, 3965.0]),
    ("ficha-furgon-iveco-daily-42s-3520-2026", [1.0, 1918.0, 112.38395474182094, 93.31453035622341, 94093.35122561807, 123136.65605914299, 1042.1756136476172, 3121.0]),
    ("ficha-furgon-iveco-daily-42s-4100-2026", [1.0, 1852.0, 128.79772761331492, 103.42041471288167, 109238.85043807628, 129917.91864559171, 1296.8369408494818, 3318.0]),
    ("ficha-moto-honda-crf250l", [1.0, 2299.0, 24.447319044170214, 53.75215587923976, 36747.42777395068, 106911.31048465415, 412.0688567648274, 2054.0]),
    ("ficha-moto-honda-pcx160", [1.0, 2257.0, 20.19760216339665, 49.56185481358228, 31797.822460204836, 99020.02356431834, 401.4733802713853, 1937.0]),
    ("ficha-moto-yamaha-mt03", [1.0, 2821.0, 24.657075100588095, 58.71382119656682, 49540.447609350245, 142970.29889442242, 594.2965524341703, 2423.0]),
    ("ficha-pickup-ford-f150-xl-2024", [1.0, 2097.0, 104.64945269305396, 90.56729656981688, 97251.14889084589, 135655.98960688605, 1056.3355501220292, 3224.0]),
    ("ficha-pickup-toyota-hilux-hl3", [1.0, 2112.0, 95.48680617053013, 90.0187761653091, 97615.56976852875, 137425.11517903826, 1054.453044016789, 3244.0]),
    ("ficha-sedan-toyota-camry-2002", [1.0, 2168.0, 85.9696516669081, 83.93315013134237, 89045.67049137063, 133625.09704321343, 1055.5061037625405, 3163.0]),
    ("ficha-suv-toyota-chr-2024", [1.0, 2149.0, 84.83159078264728, 82.20546913729878, 87274.05982827813, 134182.67608710303, 1064.5968161970936, 3110.0]),
    ("ficha-suv-toyota-highlander-2021", [1.0, 2084.0, 93.21184792830097, 84.99428563795024, 87818.30146885995, 129228.89298863795, 1054.9532300922256, 3105.0]),
    ("ficha-suv-toyota-land-cruiser-48v-2026", [1.0, 2188.0, 97.41442049092157, 87.4773937446497, 95628.29552970422, 139568.70775604248, 1060.7342895012214, 3248.0]),
    ("ficha-suv-toyota-rav4-hybrid", [1.0, 2144.0, 86.28943052365676, 82.52018165011411, 85818.8948868702, 130706.00312573643, 817.7951500652707, 3095.0]),
    ("ficha-tracto-hino-ss-2848", [1.0, 1849.0, 152.29564544096027, 104.25006601435176, 113278.83899779656, 135908.48632161785, 1337.4809837916232, 3323.0]),
    ("ficha-triciclo-honda-gyro-canopy", [1.0, 2120.0, 18.829674311322098, 50.16007009508359, 31841.05341505668, 96090.46715008936, 405.2969489965651, 1892.0]),
    ("ficha-ambulancia-sprinter-419", [1.0, 1692.0, 126.75674913460173, 101.93305848680754, 103041.82650448155, 120496.17388718078, 1304.4450371125629, 3149.0]),
    ("ficha-barredora-schmidt-swingo-200", [1.0, 2157.0, 51.80974041687265, 64.38293346921185, 45737.89164599474, 100398.14417650351, 593.9378639119757, 2298.0]),
    ("ficha-bomberos-rosenbauer-l32a-xs", [1.0, 2196.0, 194.55055565101503, 118.7379493725699, 146153.4860704522, 162199.84094956072, 1663.5192135760785, 3921.0]),
    ("ficha-bomberos-unimog-u5023-varus", [1.0, 2159.0, 156.9598237460602, 110.44542760517257, 136012.3466149064, 165344.95861324097, 1637.787907350048, 3727.0]),
    ("ficha-camabaja-tracto-fontaine-55t", [1.0, 1955.0, 309.37355907520066, 142.6691951235236, 113702.68354689734, 167539.59265406014, 2561.574161395631, 3643.0]),
    ("ficha-cargador-cat-950gc", [1.0, 3991.0, 140.67433670037977, 93.42473289689552, 125145.2517216622, 207197.41444204305, 1634.3728728379251, 4050.0]),
    ("ficha-dumper-cat-745", [1.0, 1830.0, 248.90239841756747, 121.89445202568083, 155703.90363332297, 143145.9024675758, 3367.479103806716, 4142.0]),
    ("ficha-excavadora-cat-320", [1.0, 1758.0, 142.62981418818484, 75.65178112669967, 40355.41129645442, 70983.23236101233, 442.3073821157998, 2228.0]),
    ("ficha-grua-tadano-gr-500exl", [1.0, 2508.0, 333.4471952738801, 145.8627339866307, 233616.98963872239, 239562.2538047324, 2268.787803616615, 4721.0]),
    // Re-frozen with the rear-only kinematics fix ("Rear-only steering keeps
    // the body on the path, without ringing"): the body now sits on the path
    // at every sample. Before it, here the steer rang (1 861 changes of
    // direction against 2 now), reached 71,34° past the 70,92° lock and left
    // the rear axle 1,8 mm off its place; the outline had 1 924 vertices,
    // 31,78250 m² and 45,72131 m of perimeter. Re-frozen again when the
    // tyres turning in place came to count: its rear wheels jump where the
    // curvature changes, so its rear tyres sweep there too. Before it, 1 535
    // vertices, 31,77563 m² and 45,65616 m.
    ("ficha-horquilla-linde-h25d", [1.0, 1745.0, 31.921865247376864, 46.329149264045476, 11271.78489939923, 132505.98818660894, 246.53466702919056, 1383.0]),
    ("ficha-manipulador-manitou-mt-625-h", [1.0, 2590.0, 99.20868751869374, 89.10953916547813, 117255.86757944354, 178059.7150217656, 1135.8855366667628, 3672.0]),
    ("ficha-minero-cat-777-05", [1.0, 2535.0, 512.5425876483232, 154.65545591535422, 245603.31124990998, 254004.84857258873, 2864.014563304687, 4840.0]),
    ("ficha-minero-cat-798-ac", [1.0, 2829.0, 986.2912574354652, 193.79900716519006, 334439.4664885972, 315181.3260499961, 3749.2263641457653, 5644.0]),
    ("ficha-minero-epiroc-st14", [1.0, 4256.0, 153.85635741905028, 99.19279298918387, 134301.31904813426, 166836.32740696776, 1591.6172537824978, 4598.0]),
    ("ficha-minicargador-bobcat-s650", [1.0, 4134.0, 42.0456467467724, 44.54674645326818, 15909.29798695516, 111920.72029576922, 244.68844918592305, 1497.0]),
    ("ficha-motoniveladora-cat-140", [1.0, 1596.0, 232.81645140244484, 111.85680834071083, 98327.7963642811, 102087.20672446574, 2286.509231956853, 3170.0]),
    ("ficha-retroexcavadora-case-580n-s2", [1.0, 2454.0, 111.39756688277019, 80.7793757185508, 74202.42139937116, 121097.3819437997, 783.0621374692961, 3078.0]),
    ("ficha-retroexcavadora-deere-310sl", [1.0, 2225.0, 100.78110196755213, 77.23241631761503, 63007.33090493006, 103284.85786883949, 564.4705944751923, 2854.0]),
    ("ficha-rodillo-dynapac-cc1400-vi", [1.0, 4304.0, 54.60952315405592, 69.22438979521682, 73143.65442082587, 257896.57935289037, 1616.398705603278, 3115.0]),
];

/// Every vehicle without a body plan sweeps exactly as before: the same
/// rings and vertices, and the same area, perimeter, envelopes, wheel traces
/// and outlines to 1e-9 (relative).
#[test]
#[cfg_attr(debug_assertions, ignore = "largo: correr en release")]
fn every_other_vehicle_sweeps_as_before() {
    let library = builtin();
    let mut changed = Vec::new();
    for (id, before) in BEFORE {
        let v = library
            .iter()
            .find(|v| v.id == id)
            .unwrap_or_else(|| panic!("{id}: no está en la biblioteca"));
        let now = fingerprint(&swept(v));
        let same = now.iter().zip(&before).enumerate().all(|(k, (a, b))| {
            if [0, 1, 7].contains(&k) {
                a == b
            } else {
                (a - b).abs() <= 1e-9 * b.abs().max(1.0)
            }
        });
        if !same {
            changed.push(format!("{id}: {now:?}, antes {before:?}"));
        }
    }
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}
