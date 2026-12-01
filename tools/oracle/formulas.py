"""The oracle of ricemath-steam: the IAPWS equations in mpmath (routes O, S and T).

This file is the only typed source of the coefficients. The seed author typed them from memory
(the IAPWS releases were not read in the seed session, `read: none`), and the generator checks
them against the verification values of the releases (route T, `VERIFY` below), which were
also typed from memory: two separate recalls that must agree to the printed digits.

Route O: the analytic derivatives of the dimensionless Gibbs or Helmholtz function (plain term
sums) at 60 digits. Route S: numerical derivatives (`mpmath.diff`) of the same function at 100
digits, or another closed form (a root solve of the inverse equation); it shares no derivative
code with route O.

Units (the units of IF97): p in MPa, T in K, rho in kg/m^3, v in m^3/kg, u and h in kJ/kg,
s, cp and cv in kJ/(kg K), w in m/s; viscosity in Pa s, conductivity in W/(m K), surface
tension in N/m.
"""

from collections.abc import Callable

from mpmath import mp, mpf

R = "0.461526"
TC = "647.096"
PC = "22.064"
RHOC = "322"

R1 = (
    (0, -2, "0.14632971213167"),
    (0, -1, "-0.84548187169114"),
    (0, 0, "-0.37563603672040e1"),
    (0, 1, "0.33855169168385e1"),
    (0, 2, "-0.95791963387872"),
    (0, 3, "0.15772038513228"),
    (0, 4, "-0.16616417199501e-1"),
    (0, 5, "0.81214629983568e-3"),
    (1, -9, "0.28319080123804e-3"),
    (1, -7, "-0.60706301565874e-3"),
    (1, -1, "-0.18990068218419e-1"),
    (1, 0, "-0.32529748770505e-1"),
    (1, 1, "-0.21841717175414e-1"),
    (1, 3, "-0.52838357969930e-4"),
    (2, -3, "-0.47184321073267e-3"),
    (2, 0, "-0.30001780793026e-3"),
    (2, 1, "0.47661393906987e-4"),
    (2, 3, "-0.44141845330846e-5"),
    (2, 17, "-0.72694996297594e-15"),
    (3, -4, "-0.31679644845054e-4"),
    (3, 0, "-0.28270797985312e-5"),
    (3, 6, "-0.85205128120103e-9"),
    (4, -5, "-0.22425281908000e-5"),
    (4, -2, "-0.65171222895601e-6"),
    (4, 10, "-0.14341729937924e-12"),
    (5, -8, "-0.40516996860117e-6"),
    (8, -11, "-0.12734301741641e-8"),
    (8, -6, "-0.17424871230634e-9"),
    (21, -29, "-0.68762131295531e-18"),
    (23, -31, "0.14478307828521e-19"),
    (29, -38, "0.26335781662795e-22"),
    (30, -39, "-0.11947622640071e-22"),
    (31, -40, "0.18228094581404e-23"),
    (32, -41, "-0.93537087292458e-25"),
)
R2_IDEAL = (
    (0, "-0.96927686500217e1"),
    (1, "0.10086655968018e2"),
    (-5, "-0.56087911283020e-2"),
    (-4, "0.71452738081455e-1"),
    (-3, "-0.40710498223928"),
    (-2, "0.14240819171444e1"),
    (-1, "-0.43839511319450e1"),
    (2, "-0.28408632460772"),
    (3, "0.21268463753307e-1"),
)
R2_RES = (
    (1, 0, "-0.17731742473213e-2"),
    (1, 1, "-0.17834862292358e-1"),
    (1, 2, "-0.45996013696365e-1"),
    (1, 3, "-0.57581259083432e-1"),
    (1, 6, "-0.50325278727930e-1"),
    (2, 1, "-0.33032641670203e-4"),
    (2, 2, "-0.18948987516315e-3"),
    (2, 4, "-0.39392777243355e-2"),
    (2, 7, "-0.43797295650573e-1"),
    (2, 36, "-0.26674547914087e-4"),
    (3, 0, "0.20481737692309e-7"),
    (3, 1, "0.43870667284435e-6"),
    (3, 3, "-0.32277677238570e-4"),
    (3, 6, "-0.15033924542148e-2"),
    (3, 35, "-0.40668253562649e-1"),
    (4, 1, "-0.78847309559367e-9"),
    (4, 2, "0.12790717852285e-7"),
    (4, 3, "0.48225372718507e-6"),
    (5, 7, "0.22922076337661e-5"),
    (6, 3, "-0.16714766451061e-10"),
    (6, 16, "-0.21171472321355e-2"),
    (6, 35, "-0.23895741934104e2"),
    (7, 0, "-0.59059564324270e-17"),
    (7, 11, "-0.12621808899101e-5"),
    (7, 25, "-0.38946842435739e-1"),
    (8, 8, "0.11256211360459e-10"),
    (8, 36, "-0.82311340897998e1"),
    (9, 13, "0.19809712802088e-7"),
    (10, 4, "0.10406965210174e-18"),
    (10, 10, "-0.10234747095929e-12"),
    (10, 14, "-0.10018179379511e-8"),
    (16, 29, "-0.80882908646985e-10"),
    (16, 50, "0.10693031879409"),
    (18, 57, "-0.33662250574171"),
    (20, 20, "0.89185845355421e-24"),
    (20, 35, "0.30629316876232e-12"),
    (20, 48, "-0.42002467698208e-5"),
    (21, 21, "-0.59056029685639e-25"),
    (22, 53, "0.37826947613457e-5"),
    (23, 39, "-0.12768608934681e-14"),
    (24, 26, "0.73087610595061e-28"),
    (24, 40, "0.55414715350778e-16"),
    (24, 58, "-0.94369707241210e-6"),
)
R3_N1 = "0.10658070028513e1"
R3 = (
    (0, 0, "-0.15732845290239e2"),
    (0, 1, "0.20944396974307e2"),
    (0, 2, "-0.76867707878716e1"),
    (0, 7, "0.26185947787954e1"),
    (0, 10, "-0.28080781148620e1"),
    (0, 12, "0.12053369696517e1"),
    (0, 23, "-0.84566812812502e-2"),
    (1, 2, "-0.12654315477714e1"),
    (1, 6, "-0.11524407806681e1"),
    (1, 15, "0.88521043984318"),
    (1, 17, "-0.64207765181607"),
    (2, 0, "0.38493460186671"),
    (2, 2, "-0.85214708824206"),
    (2, 6, "0.48972281541877e1"),
    (2, 7, "-0.30502617256965e1"),
    (2, 22, "0.39420536879154e-1"),
    (2, 26, "0.12558408424308"),
    (3, 0, "-0.27999329698710"),
    (3, 2, "0.13899799569460e1"),
    (3, 4, "-0.20189915023570e1"),
    (3, 16, "-0.82147637173963e-2"),
    (3, 26, "-0.47596035734923"),
    (4, 0, "0.43984074473500e-1"),
    (4, 2, "-0.44476435428739"),
    (4, 4, "0.90572070719733"),
    (4, 26, "0.70522450087967"),
    (5, 1, "0.10770512626332"),
    (5, 3, "-0.32913623258954"),
    (5, 26, "-0.50871062041158"),
    (6, 0, "-0.22175400873096e-1"),
    (6, 2, "0.94260751665092e-1"),
    (6, 26, "0.16436278447961"),
    (7, 2, "-0.13503372241348e-1"),
    (8, 26, "-0.14834345352472e-1"),
    (9, 2, "0.57922953628084e-3"),
    (9, 26, "0.32308904703711e-2"),
    (10, 0, "0.80964802996215e-4"),
    (10, 1, "-0.16557679795037e-3"),
    (11, 26, "-0.44923899061815e-4"),
)
R4 = (
    "0.11670521452767e4",
    "-0.72421316703206e6",
    "-0.17073846940092e2",
    "0.12020824702470e5",
    "-0.32325550322333e7",
    "0.14915108613530e2",
    "-0.48232657361591e4",
    "0.40511340542057e6",
    "-0.23855557567849",
    "0.65017534844798e3",
)
R5_IDEAL = (
    (0, "-0.13179983674201e2"),
    (1, "0.68540841634434e1"),
    (-3, "-0.24805148933466e-1"),
    (-2, "0.36901534980333"),
    (-1, "-0.31161318213925e1"),
    (2, "-0.32961626538917"),
)
R5_RES = (
    (1, 1, "0.15736404855259e-2"),
    (1, 2, "0.90153761673944e-3"),
    (1, 3, "-0.50270077677648e-2"),
    (2, 3, "0.22440037409485e-5"),
    (2, 9, "-0.41163275453471e-5"),
    (3, 7, "0.37919454822955e-7"),
)
B23 = (
    "0.34805185628969e3",
    "-0.11671859879975e1",
    "0.10192970039326e-2",
    "0.57254459862746e3",
    "0.13918839778870e2",
)
VISC_H0 = ("1.67752", "2.20462", "0.6366564", "-0.241605")
VISC_H1 = (
    (0, 0, "5.20094e-1"),
    (1, 0, "8.50895e-2"),
    (2, 0, "-1.08374"),
    (3, 0, "-2.89555e-1"),
    (0, 1, "2.22531e-1"),
    (1, 1, "9.99115e-1"),
    (2, 1, "1.88797"),
    (3, 1, "1.26613"),
    (5, 1, "1.20573e-1"),
    (0, 2, "-2.81378e-1"),
    (1, 2, "-9.06851e-1"),
    (2, 2, "-7.72479e-1"),
    (3, 2, "-4.89837e-1"),
    (4, 2, "-2.57040e-1"),
    (0, 3, "1.61913e-1"),
    (1, 3, "2.57399e-1"),
    (0, 4, "-3.25372e-2"),
    (3, 4, "6.98452e-2"),
    (4, 5, "8.72102e-3"),
    (3, 6, "-4.35673e-3"),
    (5, 6, "-5.93264e-4"),
)
COND_L0 = ("2.443221e-3", "1.323095e-2", "6.770357e-3", "-3.454586e-3", "4.096266e-4")
COND_L1 = (
    ("1.60397357", "-0.646013523", "0.111443906", "0.102997357", "-0.0504123634", "0.00609859258"),
    ("2.33771842", "-2.78843778", "1.53616167", "-0.463045512", "0.0832827019", "-0.00719201245"),
    ("2.19650529", "-4.54580785", "3.55777244", "-1.40944978", "0.275418278", "-0.0205938816"),
    ("-1.21051378", "1.60812989", "-0.621178141", "0.0716373224", "0", "0"),
    ("-2.7203370", "4.57586331", "-3.18369245", "1.1168348", "-0.19268305", "0.012913842"),
)
SIGMA = ("0.2358", "1.256", "-0.625")

# Route T: verification values of the releases as the seed author recalls them (printed
# digits), (function, field, a1, a2, value, half unit of the last printed digit).
VERIFY = (
    ("region1", "v", "3", "300", "0.100215168e-2", "5e-12"),
    ("region1", "h", "3", "300", "0.115331273e3", "5e-7"),
    ("region1", "u", "3", "300", "0.112324818e3", "5e-7"),
    ("region1", "s", "3", "300", "0.392294792", "5e-10"),
    ("region1", "cp", "3", "300", "0.417301218e1", "5e-9"),
    ("region1", "w", "3", "300", "0.150773921e4", "5e-6"),
    ("region1", "v", "80", "300", "0.971180894e-3", "5e-13"),
    ("region1", "h", "80", "300", "0.184142828e3", "5e-7"),
    ("region1", "u", "80", "300", "0.106448356e3", "5e-7"),
    ("region1", "s", "80", "300", "0.368563852", "5e-10"),
    ("region1", "cp", "80", "300", "0.401008987e1", "5e-9"),
    ("region1", "w", "80", "300", "0.163469054e4", "5e-6"),
    ("region1", "v", "3", "500", "0.120241800e-2", "5e-12"),
    ("region1", "h", "3", "500", "0.975542239e3", "5e-7"),
    ("region1", "u", "3", "500", "0.971934985e3", "5e-7"),
    ("region1", "s", "3", "500", "0.258041912e1", "5e-9"),
    ("region1", "cp", "3", "500", "0.465580682e1", "5e-9"),
    ("region1", "w", "3", "500", "0.124071337e4", "5e-6"),
    ("region2", "v", "0.0035", "300", "0.394913866e2", "5e-8"),
    ("region2", "h", "0.0035", "300", "0.254991145e4", "5e-6"),
    ("region2", "u", "0.0035", "300", "0.241169160e4", "5e-6"),
    ("region2", "s", "0.0035", "300", "0.852238967e1", "5e-9"),
    ("region2", "cp", "0.0035", "300", "0.191300162e1", "5e-9"),
    ("region2", "w", "0.0035", "300", "0.427920172e3", "5e-7"),
    ("region2", "v", "0.0035", "700", "0.923015898e2", "5e-8"),
    ("region2", "h", "0.0035", "700", "0.333568375e4", "5e-6"),
    ("region2", "u", "0.0035", "700", "0.301262819e4", "5e-6"),
    ("region2", "s", "0.0035", "700", "0.101749996e2", "5e-8"),
    ("region2", "cp", "0.0035", "700", "0.208141274e1", "5e-9"),
    ("region2", "w", "0.0035", "700", "0.644289068e3", "5e-7"),
    ("region2", "v", "30", "700", "0.542946619e-2", "5e-12"),
    ("region2", "h", "30", "700", "0.263149474e4", "5e-6"),
    ("region2", "u", "30", "700", "0.246861076e4", "5e-6"),
    ("region2", "s", "30", "700", "0.517540298e1", "5e-9"),
    ("region2", "cp", "30", "700", "0.103505092e2", "5e-8"),
    ("region2", "w", "30", "700", "0.480386523e3", "5e-7"),
    ("region3", "p", "500", "650", "0.255837018e2", "5e-8"),
    ("region3", "h", "500", "650", "0.186343019e4", "5e-6"),
    ("region3", "u", "500", "650", "0.181226279e4", "5e-6"),
    ("region3", "s", "500", "650", "0.405427273e1", "5e-9"),
    ("region3", "cp", "500", "650", "0.138935717e2", "5e-8"),
    ("region3", "w", "500", "650", "0.502005554e3", "5e-7"),
    ("region3", "p", "200", "650", "0.222930643e2", "5e-8"),
    ("region3", "h", "200", "650", "0.237512401e4", "5e-6"),
    ("region3", "u", "200", "650", "0.226365868e4", "5e-6"),
    ("region3", "s", "200", "650", "0.485438792e1", "5e-9"),
    ("region3", "cp", "200", "650", "0.446579342e2", "5e-8"),
    ("region3", "w", "200", "650", "0.383444594e3", "5e-7"),
    ("region3", "p", "500", "750", "0.783095639e2", "5e-8"),
    ("region3", "h", "500", "750", "0.225868845e4", "5e-6"),
    ("region3", "u", "500", "750", "0.210206932e4", "5e-6"),
    ("region3", "s", "500", "750", "0.446971906e1", "5e-9"),
    ("region3", "cp", "500", "750", "0.634165359e1", "5e-9"),
    ("region3", "w", "500", "750", "0.760696041e3", "5e-7"),
    ("saturation_pressure", "", "300", "", "0.353658941e-2", "5e-12"),
    ("saturation_pressure", "", "500", "", "0.263889776e1", "5e-9"),
    ("saturation_pressure", "", "600", "", "0.123443146e2", "5e-8"),
    ("saturation_temperature", "", "0.1", "", "0.372755919e3", "5e-7"),
    ("saturation_temperature", "", "1", "", "0.453035632e3", "5e-7"),
    ("saturation_temperature", "", "10", "", "0.584149488e3", "5e-7"),
    ("region5", "v", "0.5", "1500", "0.138455090e1", "5e-9"),
    ("region5", "h", "0.5", "1500", "0.521976855e4", "5e-6"),
    ("region5", "u", "0.5", "1500", "0.452749310e4", "5e-6"),
    ("region5", "s", "0.5", "1500", "0.965408875e1", "5e-9"),
    ("region5", "cp", "0.5", "1500", "0.261609445e1", "5e-9"),
    ("region5", "w", "0.5", "1500", "0.917068690e3", "5e-7"),
    ("region5", "v", "30", "1500", "0.230761299e-1", "5e-11"),
    ("region5", "h", "30", "1500", "0.516723514e4", "5e-6"),
    ("region5", "u", "30", "1500", "0.447495124e4", "5e-6"),
    ("region5", "s", "30", "1500", "0.772970133e1", "5e-9"),
    ("region5", "cp", "30", "1500", "0.272724317e1", "5e-9"),
    ("region5", "w", "30", "1500", "0.928548002e3", "5e-7"),
    ("region5", "v", "30", "2000", "0.311385219e-1", "5e-11"),
    ("region5", "h", "30", "2000", "0.657122604e4", "5e-6"),
    ("region5", "u", "30", "2000", "0.563707038e4", "5e-6"),
    ("region5", "s", "30", "2000", "0.853640523e1", "5e-9"),
    ("region5", "cp", "30", "2000", "0.288569882e1", "5e-9"),
    ("region5", "w", "30", "2000", "0.106736948e4", "5e-6"),
    ("b23_pressure", "", "623.15", "", "0.165291643e2", "5e-8"),
    ("b23_temperature", "", "0.165291643e2", "", "0.623150000e3", "5e-7"),
    ("viscosity", "", "998", "298.15", "889.735100e-6", "5e-13"),
    ("viscosity", "", "1200", "298.15", "1437.649467e-6", "5e-13"),
    ("viscosity", "", "1000", "373.15", "307.883622e-6", "5e-13"),
    ("viscosity", "", "1", "433.15", "14.538324e-6", "5e-13"),
    ("viscosity", "", "1000", "433.15", "217.685358e-6", "5e-13"),
    ("viscosity", "", "1", "873.15", "32.619287e-6", "5e-13"),
    ("viscosity", "", "100", "873.15", "35.802262e-6", "5e-13"),
    ("viscosity", "", "600", "873.15", "77.430195e-6", "5e-13"),
    ("viscosity", "", "1", "1173.15", "44.217245e-6", "5e-13"),
    ("viscosity", "", "100", "1173.15", "47.640433e-6", "5e-13"),
    ("viscosity", "", "400", "1173.15", "64.154608e-6", "5e-13"),
    ("thermal_conductivity_background", "", "0", "298.15", "18.4341883e-3", "5e-11"),
    ("thermal_conductivity_background", "", "998", "298.15", "607.712868e-3", "5e-10"),
    ("thermal_conductivity_background", "", "1200", "298.15", "799.038144e-3", "5e-10"),
    ("thermal_conductivity_background", "", "0", "873.15", "79.1034659e-3", "5e-11"),
    ("surface_tension", "", "273.16", "", "75.65e-3", "5e-6"),
    ("surface_tension", "", "373.15", "", "58.91e-3", "5e-6"),
)

FIELDS = ("v", "rho", "u", "h", "s", "cp", "cv", "w")
FIELDS3 = ("p", "v", "u", "h", "s", "cp", "cv", "w")
Props = dict[str, mpf]
Fn2 = Callable[[mpf, mpf], mpf]


def m(text: str) -> mpf:
    """Return the mpf of a decimal text at the working precision."""
    return mpf(text)


def term_sum(table: tuple, x: mpf, y: mpf, dx: int, dy: int) -> mpf:
    """Return the derivative d^dx/dx^dx d^dy/dy^dy of sum n x^I y^J (plain sums)."""
    total = mpf(0)
    for i, j, n in table:
        cx = mpf(1)
        for k in range(dx):
            cx *= i - k
        cy = mpf(1)
        for k in range(dy):
            cy *= j - k
        if cx != 0 and cy != 0:
            total += m(n) * cx * cy * x ** (i - dx) * y ** (j - dy)
    return total


def from_gibbs(p: mpf, t: mpf, pi: mpf, tau: mpf, g: tuple) -> Props:
    """Return the state from the Gibbs derivatives (g, g_p, g_pp, g_t, g_tt, g_pt)."""
    g0, gp, gpp, gt, gtt, gpt = g
    rt = m(R) * t
    v = rt * pi * gp / (1000 * p)
    a = gp - tau * gpt
    return {
        "v": v,
        "rho": 1 / v,
        "u": rt * (tau * gt - pi * gp),
        "h": rt * tau * gt,
        "s": m(R) * (tau * gt - g0),
        "cp": -m(R) * tau**2 * gtt,
        "cv": m(R) * (a**2 / gpp - tau**2 * gtt),
        "w": mp.sqrt(1000 * rt * gp**2 / (a**2 / (tau**2 * gtt) - gpp)),
    }


def from_helmholtz(rho: mpf, t: mpf, delta: mpf, tau: mpf, f: tuple) -> Props:
    """Return the state from the Helmholtz derivatives (f, f_d, f_dd, f_t, f_tt, f_dt)."""
    f0, fd, fdd, ft, ftt, fdt = f
    rt = m(R) * t
    b = delta * fd - delta * tau * fdt
    c = 2 * delta * fd + delta**2 * fdd
    return {
        "p": rho * rt * delta * fd / 1000,
        "v": 1 / rho,
        "u": rt * tau * ft,
        "h": rt * (tau * ft + delta * fd),
        "s": m(R) * (tau * ft - f0),
        "cp": m(R) * (b**2 / c - tau**2 * ftt),
        "cv": -m(R) * tau**2 * ftt,
        "w": mp.sqrt(1000 * rt * (c - b**2 / (tau**2 * ftt))),
    }


def numeric(fn: Fn2, x: mpf, y: mpf) -> tuple:
    """Route S: (f, f_x, f_xx, f_y, f_yy, f_xy) of fn by mpmath.diff."""
    return (
        fn(x, y),
        mp.diff(lambda a: fn(a, y), x),
        mp.diff(lambda a: fn(a, y), x, 2),
        mp.diff(lambda b: fn(x, b), y),
        mp.diff(lambda b: fn(x, b), y, 2),
        mp.diff(fn, (x, y), (1, 1)),
    )


def analytic(table: tuple, x: mpf, y: mpf) -> tuple:
    """Route O: (f, f_x, f_xx, f_y, f_yy, f_xy) of sum n x^I y^J by term sums."""
    return tuple(term_sum(table, x, y, dx, dy) for dx, dy in GRID)


GRID = ((0, 0), (1, 0), (2, 0), (0, 1), (0, 2), (1, 1))


def ideal(table: tuple, tau: mpf) -> tuple:
    """Return (g0, g0_t, g0_tt) of the ideal-gas sum n tau^J (without ln pi)."""
    one = tuple((0, j, n) for j, n in table)
    return tuple(term_sum(one, mpf(1), tau, 0, d) for d in range(3))


def region1(p: mpf, t: mpf, *, route: str) -> Props:
    """Region 1: the Gibbs equation of the liquid."""
    pi, tau = p / m("16.53"), 1386 / t
    if route == "O":
        x, y = m("7.1") - pi, tau - m("1.222")
        f = analytic(R1, x, y)
        g = (f[0], -f[1], f[2], f[3], f[4], -f[5])
    else:
        g = numeric(lambda a, b: term_sum(R1, m("7.1") - a, b - m("1.222"), 0, 0), pi, tau)
    return from_gibbs(p, t, pi, tau, g)


def gibbs_ideal_plus(
    p_star: str, t_star: str, ideal_table: tuple, res: tuple, shift: str
) -> Callable[..., Props]:
    """Return the region function of an ideal part plus a residual part (regions 2 and 5)."""

    def region(p: mpf, t: mpf, *, route: str) -> Props:
        pi, tau = p / m(p_star), m(t_star) / t
        if route == "O":
            f = analytic(res, pi, tau - m(shift))
            i0 = ideal(ideal_table, tau)
            g = (
                mp.log(pi) + i0[0] + f[0],
                1 / pi + f[1],
                -1 / pi**2 + f[2],
                i0[1] + f[3],
                i0[2] + f[4],
                f[5],
            )
        else:

            def whole(a: mpf, b: mpf) -> mpf:
                return mp.log(a) + ideal(ideal_table, b)[0] + term_sum(res, a, b - m(shift), 0, 0)

            g = numeric(whole, pi, tau)
        return from_gibbs(p, t, pi, tau, g)

    return region


region2 = gibbs_ideal_plus("1", "540", R2_IDEAL, R2_RES, "0.5")
region5 = gibbs_ideal_plus("1", "1000", R5_IDEAL, R5_RES, "0")


def region3(rho: mpf, t: mpf, *, route: str) -> Props:
    """Region 3: the Helmholtz equation in density and temperature."""
    delta, tau = rho / m(RHOC), m(TC) / t
    n1 = m(R3_N1)
    if route == "O":
        f = analytic(R3, delta, tau)
        fs = (
            n1 * mp.log(delta) + f[0],
            n1 / delta + f[1],
            -n1 / delta**2 + f[2],
            f[3],
            f[4],
            f[5],
        )
    else:
        fs = numeric(lambda a, b: n1 * mp.log(a) + term_sum(R3, a, b, 0, 0), delta, tau)
    return from_helmholtz(rho, t, delta, tau, fs)


def saturation_pressure(t: mpf, *, route: str) -> mpf:
    """Region 4: the saturation pressure; route S solves the implicit equation in beta."""
    n = [m(c) for c in R4]
    th = t + n[8] / (t - n[9])
    a = th**2 + n[0] * th + n[1]
    b = n[2] * th**2 + n[3] * th + n[4]
    c = n[5] * th**2 + n[6] * th + n[7]
    if route == "O":
        return (2 * c / (-b + mp.sqrt(b**2 - 4 * a * c))) ** 4
    beta = mp.findroot(lambda x: a * x**2 + b * x + c, mpf(1) / 2)
    return beta**4


def saturation_temperature(p: mpf, *, route: str) -> mpf:
    """Region 4: the saturation temperature; route S solves p_s(T) = p."""
    if route == "S":
        return mp.findroot(
            lambda x: saturation_pressure(x, route="O") - p,
            (mpf(273), mpf("647.2")),
            solver="anderson",
        )
    n = [m(c) for c in R4]
    beta = p ** (mpf(1) / 4)
    e = beta**2 + n[2] * beta + n[5]
    f = n[0] * beta**2 + n[3] * beta + n[6]
    g = n[1] * beta**2 + n[4] * beta + n[7]
    d = 2 * g / (-f - mp.sqrt(f**2 - 4 * e * g))
    return (n[9] + d - mp.sqrt((n[9] + d) ** 2 - 4 * (n[8] + n[9] * d))) / 2


def b23_pressure(t: mpf, *, route: str) -> mpf:
    """Return the pressure on the boundary of regions 2 and 3; route S inverts T(p)."""
    n = [m(c) for c in B23]
    if route == "S":
        return n[4] + n[2] * (t - n[3]) ** 2
    return n[0] + n[1] * t + n[2] * t**2


def b23_temperature(p: mpf, *, route: str) -> mpf:
    """Return the temperature on the boundary of regions 2 and 3; route S solves p(T) = p."""
    n = [m(c) for c in B23]
    if route == "S":
        return mp.findroot(
            lambda x: b23_pressure(x, route="O") - p, (mpf(600), mpf(900)), solver="anderson"
        )
    return n[3] + mp.sqrt((p - n[4]) / n[2])


def surface_tension(t: mpf, *, route: str) -> mpf:
    """IAPWS surface tension (N/m); route S by exp and log."""
    b, mu, bb = (m(c) for c in SIGMA)
    tau = 1 - t / m(TC)
    if tau <= 0:
        # t is the critical temperature rounded to the type (the crate's tau is exactly 0).
        return mpf(0)
    if route == "S":
        return b * mp.exp(mu * mp.log(tau) + mp.log(1 + bb * tau))
    return b * tau**mu * (1 + bb * tau)


def transport(rho: mpf, t: mpf, h0: tuple, h1: tuple, *, route: str) -> tuple[mpf, mpf]:
    """Return the dilute-gas part and the exponential density part of a transport property."""
    tb, d = t / m(TC), rho / m(RHOC)
    zero = mp.sqrt(tb) / sum(m(h) / tb**k for k, h in enumerate(h0))
    if route == "O":
        s = sum(m(h) * (1 / tb - 1) ** i * (d - 1) ** j for i, j, h in h1)
    else:
        s = mpf(0)
        for j in sorted({j for _, j, _ in h1}, reverse=True):
            s += (d - 1) ** j * sum(m(h) * (1 / tb - 1) ** i for i, jj, h in h1 if jj == j)
    return zero, mp.exp(d * s)


def viscosity(rho: mpf, t: mpf, *, route: str) -> mpf:
    """IAPWS 2008 viscosity for industrial use (mu2 = 1), in Pa s."""
    zero, one = transport(rho, t, VISC_H0, VISC_H1, route=route)
    return 100 * zero * one / 10**6


COND_TABLE = tuple(
    (i, j, COND_L1[i][j]) for i in range(5) for j in range(6) if COND_L1[i][j] != "0"
)


def thermal_conductivity_background(rho: mpf, t: mpf, *, route: str) -> mpf:
    """IAPWS 2011 thermal conductivity without the critical enhancement, in W/(m K)."""
    zero, one = transport(rho, t, COND_L0, COND_TABLE, route=route)
    return zero * one / 1000
