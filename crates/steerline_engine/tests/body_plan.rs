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
/// 0,55 m on the Bobcat where it was 3,95 m. Of all of them, the vertices, the
/// area and the perimeter are frozen again on 2026-12-24: since then the steps
/// in which a unit moves in a straight line are swept in one go
/// (`straight_runs`), so the straights have other vertices. The area changed
/// by up to 4,2e-7 of itself, and the perimeter by up to 7,7e-9.
/// Of the WB-12 and the WB-20D, the Cat 950GC, the Linde H25D, the Epiroc ST14
/// and the Dynapac CC1400, the side envelopes, of the preview, are frozen again
/// the same day: a unit that turns less than 1e-8 rad in a step counts as going
/// straight (`NO_TURN`), and they have up to 7 points more or 3 fewer. Their exact
/// outline is the same.
/// Of the five machines drawn with their two frames (the Cat 950GC, the Cat 745,
/// the Epiroc ST14, the Cat 140 and the Dynapac CC1400), all of it is frozen
/// again the same day: they have a pose where each curve begins, where the frame
/// of the grader starts or stops bending, and more where a frame swings fast
/// (`closer`, in `src/kinematics.rs`). Without them the sweep cut the corners
/// that turn there: here it grows by up to 4,5 mm (the Cat 745) and, between
/// closer poses, shrinks by up to 4,7 mm.
#[rustfmt::skip]
const BEFORE: [(&str, [f64; 8]); 69] = [
    ("yutong-e12", [1.0, 2036.0, 243.58048973059516, 137.1325121834285, 173689.91646232145, 172408.80679880804, 1948.6145681467733, 4087.0]),
    ("yutong-e9", [1.0, 1667.0, 176.31112204396334, 113.28322604248577, 118776.63676129385, 123988.40673345774, 1631.2034600938432, 3331.0]),
    ("mercedes-benz-o500u", [1.0, 2179.0, 244.32121814831112, 142.0145716268542, 194654.38028508064, 194667.66866765427, 2339.9340967931607, 4307.0]),
    ("redevu-auto-468", [1.0, 2894.0, 98.61820386146813, 99.45194202012073, 148924.03752612218, 219442.49258125603, 1388.7017417879906, 4143.0]),
    ("redevu-auto-579", [1.0, 2188.0, 119.7696141188345, 98.91555712743674, 116259.19869862363, 154522.2349283396, 1334.6931444086506, 3504.0]),
    ("redevu-bus-interurbano", [1.0, 2545.0, 300.5339981187926, 164.742982339825, 276762.2969223249, 283610.31432287634, 3212.9318373735714, 5031.0]),
    ("redevu-camion-2-ejes", [1.0, 2381.0, 233.7397504193064, 150.78106460373036, 246083.2387471393, 256472.04860132159, 2801.6262534441757, 4702.0]),
    ("redevu-bus-clase-a", [1.0, 2381.0, 225.95769088724182, 145.7036825328686, 209788.13579950776, 220605.49001403188, 2646.628954737897, 4536.0]),
    ("redevu-bus-clase-b", [1.0, 2610.0, 314.4994940095295, 167.26849450475817, 268524.4196962722, 279221.95436748606, 3097.608122903901, 5050.0]),
    ("redevu-bus-articulado-clase-c", [1.0, 2340.0, 301.9297122549994, 163.13328996261205, 207102.28194691477, 298642.5067329693, 4730.462432127504, 4636.0]),
    ("aashto-wb-12", [1.0, 3122.0, 260.26685348701216, 153.20077006127002, 216385.7226068558, 424173.1110557247, 5252.009708790221, 4652.0]),
    ("aashto-wb-19", [1.0, 2609.0, 388.8040076740134, 178.90080427921154, 239028.8588271403, 366861.12945166323, 5628.629823135336, 4835.0]),
    ("aashto-wb-20", [1.0, 2582.0, 409.91656146257696, 181.04527193290468, 233700.55629707754, 360762.40516043414, 5569.451093634734, 4839.0]),
    ("aashto-wb-20d", [1.0, 3941.0, 336.44850661403615, 181.78592698259968, 270634.99498628534, 857999.345670019, 10492.657426009457, 5795.0]),
    ("redevu-tracto-semirremolque", [1.0, 2622.0, 328.8757542827935, 171.09159982880456, 241009.51360567473, 383379.1069467219, 5887.649431949514, 4729.0]),
    ("aashto-bus-12", [1.0, 2423.0, 285.4734133817017, 156.91103697267553, 239367.78206588828, 247669.9332413944, 2710.378564338836, 4727.0]),
    ("aashto-su-12", [1.0, 3008.0, 297.3315135817032, 181.31028045342634, 353979.84333521686, 371395.6962088919, 4176.232746696561, 5730.0]),
    ("dg2018-b2", [1.0, 2447.0, 307.6763871080411, 161.32452416643906, 250082.40189289383, 256478.33065058204, 3165.943020990635, 4823.0]),
    ("dg2018-b3-1", [1.0, 2732.0, 315.3557264703929, 170.40029754310473, 289742.91433967324, 291914.97144452133, 3147.1295330979888, 5281.0]),
    ("dg2018-t2s1", [1.0, 2541.0, 391.0670411373172, 178.1386233222545, 238499.6823013238, 368882.1349629571, 5681.3278407557955, 4797.0]),
    ("dg2018-t3s3", [1.0, 2701.0, 378.076506086818, 178.28771272105854, 242237.6961597215, 376091.2184295149, 5742.19962071006, 4861.0]),
    ("ficha-automovil-toyota-auris", [1.0, 2077.0, 78.97702351008476, 79.29253918392027, 80291.81666263833, 125673.82418553042, 819.8165345830821, 2980.0]),
    ("ficha-automovil-toyota-aygo-x", [1.0, 2008.0, 71.11016311693794, 73.85457075809674, 70313.05885232403, 116374.358444035, 811.9882275567973, 2801.0]),
    ("ficha-automovil-toyota-corolla-hatch-2023", [1.0, 2044.0, 80.99250467702133, 79.72115619667099, 79814.60388747815, 123754.6347373013, 818.3970644809235, 2968.0]),
    ("ficha-automovil-toyota-corolla-touring-2023", [1.0, 2049.0, 81.92625506591959, 80.30415329780716, 78998.57672890666, 121089.36889027635, 810.8555102545297, 2966.0]),
    ("ficha-automovil-toyota-gt86-2017", [1.0, 2180.0, 80.75548612067902, 81.05214233734142, 86258.61026985457, 134665.2694505327, 822.2929610216374, 3115.0]),
    ("ficha-automovil-toyota-prius-2021", [1.0, 1985.0, 79.86967198027646, 79.20921999557117, 76474.34209164756, 117555.7766689577, 812.1458503026199, 2900.0]),
    ("ficha-automovil-toyota-yaris-2022", [1.0, 2108.0, 76.97686493977328, 78.679568955687, 80486.26015951912, 127962.93108969362, 822.1023650414494, 2979.0]),
    ("ficha-bicicleta", [1.0, 2483.0, 19.219746180640215, 47.28810746361687, 30478.98383446861, 105924.95208021726, 400.23865114024863, 1917.0]),
    ("ficha-bus-fuso-rosa-lwb-standard", [1.0, 1682.0, 131.58974755636672, 103.0145619960304, 99100.25722109008, 112568.88738440888, 1270.6214931203276, 3125.0]),
    ("ficha-bus-fuso-rosa-swb-22", [1.0, 1726.0, 117.34520991896977, 94.71448160157817, 86658.95107064879, 106667.38377305123, 1006.6501135196044, 2983.0]),
    ("ficha-bus-marcopolo-paradiso-1800dd", [1.0, 2515.0, 329.4177870078344, 165.17128405944823, 251111.7311402526, 254809.8604403452, 3109.700626263252, 4907.0]),
    ("ficha-camion-hino-300-616-tolva-2525", [1.0, 2097.0, 81.8860498249828, 77.80228503585367, 74645.51823939971, 117242.33904377036, 801.3223403705638, 2950.0]),
    ("ficha-camion-hino-300-717-tolva", [1.0, 1759.0, 108.41966009417021, 87.53809960396913, 79724.72482792837, 107046.54253859067, 1036.0086431434574, 2864.0]),
    ("ficha-camion-mixer-arocs-3236", [1.0, 2268.0, 228.20843034633253, 143.35293935154274, 212377.50845970892, 219005.2245821444, 2354.814235576357, 4431.0]),
    ("ficha-camion-recolector-econic-faun", [1.0, 2286.0, 188.56561492953003, 118.82908437339232, 139913.95287054492, 162816.64008634345, 1555.7953663050725, 3965.0]),
    ("ficha-furgon-iveco-daily-42s-3520-2026", [1.0, 1898.0, 112.38395460621359, 93.31453040101692, 94093.35122561807, 123136.65605914299, 1042.1756136476172, 3121.0]),
    ("ficha-furgon-iveco-daily-42s-4100-2026", [1.0, 1852.0, 128.79772730126305, 103.42041451946163, 109238.85043807628, 129917.91864559171, 1296.8369408494818, 3318.0]),
    ("ficha-moto-honda-crf250l", [1.0, 2306.0, 24.44731933541557, 53.752156100423434, 36747.42777395068, 106911.31048465415, 412.0688567648274, 2054.0]),
    ("ficha-moto-honda-pcx160", [1.0, 2254.0, 20.19760194499224, 49.5618547301483, 31797.822460204836, 99020.02356431834, 401.4733802713853, 1937.0]),
    ("ficha-moto-yamaha-mt03", [1.0, 2808.0, 24.65708533683419, 58.7138210174326, 49540.447609350245, 142970.29889442242, 594.2965524341703, 2423.0]),
    ("ficha-pickup-ford-f150-xl-2024", [1.0, 2077.0, 104.64945234014183, 90.56729632912753, 97251.14889084589, 135655.98960688605, 1056.3355501220292, 3224.0]),
    ("ficha-pickup-toyota-hilux-hl3", [1.0, 2106.0, 95.4868061446465, 90.01877602921506, 97615.56976852875, 137425.11517903826, 1054.453044016789, 3244.0]),
    ("ficha-sedan-toyota-camry-2002", [1.0, 2167.0, 85.96965155945715, 83.93315008193059, 89045.67049137063, 133625.09704321343, 1055.5061037625405, 3163.0]),
    ("ficha-suv-toyota-chr-2024", [1.0, 2165.0, 84.83159066316632, 82.20546955872304, 87274.05982827813, 134182.67608710303, 1064.5968161970936, 3110.0]),
    ("ficha-suv-toyota-highlander-2021", [1.0, 2095.0, 93.21184786340366, 84.99428588279804, 87818.30146885995, 129228.89298863795, 1054.9532300922256, 3105.0]),
    ("ficha-suv-toyota-land-cruiser-48v-2026", [1.0, 2182.0, 97.4144202574745, 87.47739374878373, 95628.29552970422, 139568.70775604248, 1060.7342895012214, 3248.0]),
    ("ficha-suv-toyota-rav4-hybrid", [1.0, 2130.0, 86.28943026015169, 82.52018130839623, 85818.8948868702, 130706.00312573643, 817.7951500652707, 3095.0]),
    ("ficha-tracto-hino-ss-2848", [1.0, 1849.0, 152.2956452002266, 104.25006621222661, 113278.83899779656, 135908.48632161785, 1337.4809837916232, 3323.0]),
    ("ficha-triciclo-honda-gyro-canopy", [1.0, 2115.0, 18.82967430763489, 50.16006979348936, 31841.05341505668, 96090.46715008936, 405.2969489965651, 1892.0]),
    ("ficha-ambulancia-sprinter-419", [1.0, 1695.0, 126.75674984572312, 101.9330587403471, 103041.82650448155, 120496.17388718078, 1304.4450371125629, 3149.0]),
    ("ficha-barredora-schmidt-swingo-200", [1.0, 2142.0, 51.80974034281097, 64.3829332024141, 45737.89164599474, 100398.14417650351, 593.9378639119757, 2298.0]),
    ("ficha-bomberos-rosenbauer-l32a-xs", [1.0, 2199.0, 194.55055477059324, 118.73794975167259, 146153.4860704522, 162199.84094956072, 1663.5192135760785, 3921.0]),
    ("ficha-bomberos-unimog-u5023-varus", [1.0, 2153.0, 156.95982349223183, 110.44542768598183, 136012.3466149064, 165344.95861324097, 1637.787907350048, 3727.0]),
    ("ficha-camabaja-tracto-fontaine-55t", [1.0, 1962.0, 309.3735596337136, 142.6691950849228, 113702.68354689734, 167539.59265406014, 2561.574161395631, 3643.0]),
    ("ficha-cargador-cat-950gc", [1.0, 3150.0, 140.6748661324146, 93.42537641385427, 125405.45941269462, 209883.69639097148, 1634.3728927189875, 4060.0]),
    ("ficha-dumper-cat-745", [1.0, 1823.0, 248.9031569735169, 121.89536757084083, 156558.10133828578, 146036.6954457783, 3367.1645307479794, 4161.0]),
    ("ficha-excavadora-cat-320", [1.0, 1785.0, 142.62981419503865, 75.65178170179735, 40355.41129645442, 70983.23236101233, 442.3073821157998, 2228.0]),
    ("ficha-grua-tadano-gr-500exl", [1.0, 2514.0, 333.44719396644797, 145.86273390360057, 233616.98963872239, 239562.2538047324, 2268.787803616615, 4721.0]),
    // Re-frozen with the rear-only kinematics fix ("Rear-only steering keeps
    // the body on the path, without ringing"): the body now sits on the path
    // at every sample. Before it, here the steer rang (1 861 changes of
    // direction against 2 now), reached 71,34° past the 70,92° lock and left
    // the rear axle 1,8 mm off its place; the outline had 1 924 vertices,
    // 31,78250 m² and 45,72131 m of perimeter. Re-frozen again when the
    // tyres turning in place came to count: its rear wheels jump where the
    // curvature changes, so its rear tyres sweep there too. Before it, 1 535
    // vertices, 31,77563 m² and 45,65616 m.
    ("ficha-horquilla-linde-h25d", [1.0, 1185.0, 31.92186516729841, 46.329149478375335, 11271.784429407511, 132505.98818660894, 246.53466702919056, 1383.0]),
    ("ficha-manipulador-manitou-mt-625-h", [1.0, 2585.0, 99.20869322676481, 89.10953898807824, 117255.86757944354, 178059.7150217656, 1135.8855366667628, 3672.0]),
    ("ficha-minero-cat-777-05", [1.0, 2535.0, 512.5425878624618, 154.65545550548396, 245603.31124990998, 254004.84857258873, 2864.014563304687, 4840.0]),
    ("ficha-minero-cat-798-ac", [1.0, 2843.0, 986.2912571120307, 193.7990068660999, 334439.4664885972, 315181.3260499961, 3749.2263641457653, 5644.0]),
    ("ficha-minero-epiroc-st14", [1.0, 2664.0, 153.85520654360923, 99.19418933179838, 135239.38229346692, 170512.2466370198, 1591.6172663756877, 4638.0]),
    ("ficha-minicargador-bobcat-s650", [1.0, 2612.0, 42.04564820431141, 44.54674618549878, 15909.29798695516, 111920.72029576922, 244.68844918592305, 1497.0]),
    ("ficha-motoniveladora-cat-140", [1.0, 1633.0, 232.81533115980412, 111.85702734416417, 99417.13144844444, 105561.59117657528, 2286.5092320855797, 3198.0]),
    ("ficha-retroexcavadora-case-580n-s2", [1.0, 2450.0, 111.3975665422121, 80.77937557950096, 74202.42139937116, 121097.3819437997, 783.0621374692961, 3078.0]),
    ("ficha-retroexcavadora-deere-310sl", [1.0, 2219.0, 100.7811018825538, 77.23241606997212, 63007.33090493006, 103284.85786883949, 564.4705944751923, 2854.0]),
    ("ficha-rodillo-dynapac-cc1400-vi", [1.0, 4164.0, 54.60957383480278, 69.22446426449812, 72705.47642288049, 258429.51009416336, 1616.3987079136116, 3112.0]),
];

/// Every vehicle without a body plan sweeps as it was frozen (`BEFORE`): the
/// same rings and vertices, and the same area, perimeter, envelopes, wheel
/// traces and outlines to 1e-9 (relative).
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
