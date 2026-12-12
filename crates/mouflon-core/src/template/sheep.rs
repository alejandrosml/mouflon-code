//! Le mouton : les chiffres de son gabarit, chacun avec sa source.
//!
//! - **La colonne**, de l'atlas à la dernière lombaire : vingt-six
//!   articulations mesurées une à une sur des colonnes de moutons, sous un
//!   effort pur de flexion puis d'extension (Wilke, Kettler et Claes 1997,
//!   « Are sheep spines a valid biomechanical model for human spines? »,
//!   *Spine* 22, p. 2365-2374, tableaux 1 et 2 : amplitude et zone neutre).
//! - **Le crâne sur l'atlas** : pas de mesure sur le mouton ; celle du
//!   cheval (Clayton et Townsend 1989, « Kinematics of the cervical spine of
//!   the adult horse », *Equine Veterinary Journal* 21, p. 189-192).
//! - **La dernière lombaire sur le sacrum** : la loi trouvée sur 78 espèces
//!   d'ongulés à doigts pairs, selon la masse (Belyaev, Kuznetsov et
//!   Prilepskaya 2022, « From dorsomobility to dorsostability », *Journal of
//!   Anatomy* 241, p. 420-436).
//! - **Les pattes** : devant, les os de Mérinos adultes (Cake et al. 2006,
//!   *Australian Journal of Agricultural Research* 57, p. 699-706) ;
//!   derrière, d'une articulation à l'autre, et le bassin, des Rambouillet
//!   passés au scanner (Henry et al. 2025, *Journal of Biomechanics*
//!   190:112848) ; le calcanéum, vingt-six brebis Shetland (Davis 1996,
//!   « Measurements of a group of adult female Shetland sheep skeletons from
//!   a single flock: a baseline for zooarchaeologists », *Journal of
//!   Archaeological Science* 23, p. 593-612, tableau 2).
//! - **Les articulations des pattes** : vingt brebis Santa Inês, debout,
//!   pliées à la main (Govoni et al. 2012, « Goniometric measurements of the
//!   forelimb and hindlimb joints in sheep », *Veterinary and Comparative
//!   Orthopaedics and Traumatology* 25, p. 297-300).
//! - **Le poids sur les pattes** : dix-huit brebis au pas sur une piste qui
//!   mesure les appuis (Kim et Breur 2008, « Temporospatial and kinetic
//!   characteristics of sheep walking on a pressure sensing walkway »,
//!   *Canadian Journal of Veterinary Research* 72, p. 50-55).
//! - **Les masses** : la patte de derrière, des Rambouillet passés au
//!   scanner (Henry et al. 2025) ; la tête, de jeunes moutons pesés à
//!   l'abattage (Gharaybeh, McManus, Arnold et Dudzinski 1969, « Body
//!   composition of young sheep. I », *Journal of Agricultural Science* 72,
//!   p. 65-75) ; le reste d'après le cheval, faute de mouton pesé morceau
//!   par morceau ([`WARMBLOOD`]).

use super::{
    Build, Digits, Hinge, Joint, LongBones, Origin, Region, Segment, SegmentMass, Skull, Spine,
    WARMBLOOD,
};

/// Le nombre de vertèbres du cou.
pub const CERVICAL: usize = 7;
/// Le nombre de vertèbres thoraciques, celles qui portent les côtes.
pub const THORACIC: usize = 13;
/// Le nombre de vertèbres lombaires : sept chez les moutons mesurés (un
/// mouton en a six ou sept).
pub const LUMBAR: usize = 7;

/// La colonne du mouton, du crâne au sacrum.
pub const SPINE: Spine = Spine::new(&JOINTS);

/// Une articulation de Wilke et al. (1997) : flexion, extension, puis la zone
/// neutre de chacune, en degrés.
const fn wilke(
    name: &'static str,
    region: Region,
    flexion: f32,
    extension: f32,
    slack_flexion: f32,
    slack_extension: f32,
) -> Joint {
    Joint {
        name,
        region,
        flexion,
        extension,
        slack_flexion,
        slack_extension,
        origin: Origin::Measured,
    }
}

/// Le crâne sur l'atlas, chez le cheval : 86,4 degrés de la flexion à
/// l'extension, en moyenne sur quatorze encolures pliées à la main (Clayton
/// et Townsend 1989). L'article mesure le mouvement d'un bout à l'autre, sans
/// dire la part de chaque sens : moitié, moitié.
const ATLANTO_OCCIPITAL: f32 = 86.4;

/// La masse du mouton, en kilogrammes, pour laquelle l'articulation du bassin
/// est calculée : celle d'une brebis adulte de taille moyenne.
pub const PELVIS_MASS: f32 = 60.0;

/// La dernière lombaire sur le sacrum, de la flexion à l'extension : chez les
/// ongulés à doigts pairs, 28,913 × masse^−0,146 degrés (Belyaev et al.
/// 2022), soit 15,9 pour [`PELVIS_MASS`].
const LUMBOSACRAL: f32 = 15.9;

/// Sa flexion : celle d'une articulation lombaire ordinaire. Ce que le bassin
/// a de plus que les reins, il l'a en extension (Gál 1993, sur le mouton,
/// d'après Belyaev et al. 2022).
const LUMBOSACRAL_FLEXION: f32 = 4.1;

const JOINTS: [Joint; 28] = [
    Joint {
        name: "crâne–C1",
        region: Region::Poll,
        flexion: ATLANTO_OCCIPITAL / 2.0,
        extension: ATLANTO_OCCIPITAL / 2.0,
        slack_flexion: 0.0,
        slack_extension: 0.0,
        origin: Origin::Borrowed,
    },
    wilke("C1–C2", Region::Poll, 24.96, 25.36, 22.08, 20.96),
    wilke("C2–C3", Region::Neck, 2.75, 3.19, 1.30, 1.22),
    wilke("C3–C4", Region::Neck, 5.56, 5.72, 3.36, 2.75),
    wilke("C4–C5", Region::Neck, 6.51, 8.05, 4.19, 3.85),
    wilke("C5–C6", Region::Neck, 8.40, 9.59, 5.41, 5.02),
    wilke("C6–C7", Region::Neck, 11.09, 12.20, 7.95, 6.70),
    wilke("C7–T1", Region::Neck, 6.82, 7.25, 4.05, 3.88),
    wilke("T1–T2", Region::Back, 3.51, 4.57, 0.65, 0.65),
    wilke("T2–T3", Region::Back, 2.30, 3.29, 0.48, 0.56),
    wilke("T3–T4", Region::Back, 2.43, 2.84, 0.39, 0.41),
    wilke("T4–T5", Region::Back, 2.52, 3.11, 0.35, 0.43),
    wilke("T5–T6", Region::Back, 2.81, 3.44, 0.39, 0.33),
    wilke("T6–T7", Region::Back, 3.02, 3.51, 0.37, 0.48),
    wilke("T7–T8", Region::Back, 2.61, 3.51, 0.35, 0.48),
    wilke("T8–T9", Region::Back, 2.03, 2.86, 0.37, 0.41),
    wilke("T9–T10", Region::Back, 2.16, 2.81, 0.22, 0.26),
    wilke("T10–T11", Region::Back, 1.93, 2.55, 0.20, 0.26),
    wilke("T11–T12", Region::Back, 2.27, 3.08, 0.43, 0.41),
    wilke("T12–T13", Region::Back, 2.57, 3.36, 0.48, 0.41),
    wilke("T13–L1", Region::Loins, 3.13, 4.88, 0.80, 0.72),
    wilke("L1–L2", Region::Loins, 3.99, 5.70, 1.39, 1.10),
    wilke("L2–L3", Region::Loins, 3.97, 5.60, 1.71, 1.28),
    wilke("L3–L4", Region::Loins, 4.02, 5.08, 1.48, 1.30),
    wilke("L4–L5", Region::Loins, 4.07, 4.57, 1.32, 1.04),
    wilke("L5–L6", Region::Loins, 3.24, 3.89, 0.59, 0.59),
    wilke("L6–L7", Region::Loins, 5.29, 5.72, 1.69, 1.79),
    Joint {
        name: "L7–sacrum",
        region: Region::Pelvis,
        flexion: LUMBOSACRAL_FLEXION,
        extension: LUMBOSACRAL - LUMBOSACRAL_FLEXION,
        slack_flexion: 0.0,
        slack_extension: 0.0,
        origin: Origin::Derived,
    },
];

/// Les pattes du mouton, en millimètres.
///
/// Devant, les os de Mérinos adultes, béliers castrés : la longueur vers
/// laquelle tend chaque os, d'après quatre-vingt-quatre moutons de trois
/// mois à trois ans (Cake, Gardner, Boyce, Loader et Pethick 2006,
/// « Forelimb bone growth and mineral maturation as potential indices of
/// skeletal maturity in sheep », *Australian Journal of Agricultural
/// Research* 57, p. 699-706, tableau 3). L'omoplate est mesurée sans son
/// cartilage.
///
/// Derrière, des Rambouillet de quatorze mois passés au scanner : ce qui
/// sépare le centre d'une articulation du centre de la suivante, et le
/// bassin du milieu des pointes des hanches au milieu des pointes des
/// fesses (Henry, Benner, CoVan, Helin, Gaddy, Suva et Robbins 2025,
/// « Modeling and prediction of body segment inertial properties of sheep
/// from tomographic imaging », *Journal of Biomechanics* 190:112848,
/// tableau 1). Le canon de derrière y va du milieu des malléoles au
/// boulet : il compte le bas du jarret.
///
/// La cuisse et la jambe gardent ensemble la longueur de cet article
/// (210,4 et 220,1 mm), mais pas son partage : il prend le centre du grasset
/// au milieu des épicondyles du tibia, sous l'interligne, ce qui allonge la
/// cuisse aux dépens de la jambe (1,05). Les os disent autre chose : le
/// tibia fait 1,16 fois le fémur chez le Mérinos, à huit mois comme à
/// maturité, et de 1,06 à 1,18 selon le croisement (Cake, Boyce, Gardner,
/// Hopkins et Pethick 2007, « Genotype and gender effects on sheep limb bone
/// growth and maturation: selection for loin depth causes bone
/// hypotrophy », *Australian Journal of Experimental Agriculture* 47,
/// p. 1128-1136, figures 2 et 3) ; 1,19 chez la brebis Shetland (155,2 et
/// 184,8 mm ; Davis 1996, tableau 2). Le partage est celui du Mérinos.
///
/// D'une race à l'autre ces rapports changent : chez la brebis Shetland,
/// l'avant-bras fait 1,17 fois le bras (116,3 et 136,6 mm ; Davis 1996,
/// tableau 2), contre 1,07 ici.
pub const LONG_BONES: LongBones = LongBones {
    scapula: 178.2,
    humerus: 169.0,
    radius: 180.8,
    metacarpal: 140.6,
    pelvis: 197.5,
    femur: 199.3,
    tibia: 231.2,
    metatarsal: 180.0,
    origin: Origin::Measured,
};

/// Une articulation de Govoni et al. (2012) : l'angle de la flexion complète,
/// puis celui de l'extension complète.
const fn govoni(flexed: f32, extended: f32) -> Hinge {
    Hinge {
        flexed,
        extended,
        origin: Origin::Summary,
    }
}

/// L'épaule, entre l'omoplate et le bras.
pub const SHOULDER: Hinge = govoni(88.0, 144.0);
/// Le coude, entre le bras et l'avant-bras.
pub const ELBOW: Hinge = govoni(34.0, 145.0);
/// Le carpe, le « genou » de devant, entre l'avant-bras et le canon.
pub const CARPUS: Hinge = govoni(20.0, 170.0);
/// La hanche, entre le bassin et la cuisse.
pub const HIP: Hinge = govoni(54.0, 143.0);
/// Le grasset, entre la cuisse et la jambe.
pub const STIFLE: Hinge = govoni(46.0, 146.0);
/// Le jarret, entre la jambe et le canon de derrière.
pub const HOCK: Hinge = govoni(35.0, 163.0);

/// La part du poids du corps que portent les deux pattes de devant, au pas ;
/// le reste est sur celles de derrière (Kim et Breur 2008 : 59 % et 41 %).
pub const FORE_LOAD: f32 = 0.59;

/// Ce que pèsent ensemble les parties du cheval de [`WARMBLOOD`], les
/// pattes comptées des deux côtés, en kilogrammes.
const HORSE_PARTS: f32 = 527.05;

/// Une partie du corps pesée chez le cheval, en pour cent de l'animal.
const fn as_the_horse(index: usize) -> SegmentMass {
    let part = WARMBLOOD[index];
    SegmentMass {
        mass: 100.0 * part.mass / HORSE_PARTS,
        ..part
    }
}

/// Un morceau de la patte de derrière du mouton : sa masse en pour cent de
/// l'animal, puis son centre de gravité le long de la ligne qui va d'une
/// articulation à la suivante et à l'écart d'elle, vers l'avant, en
/// fractions de sa longueur. Seize Rambouillet passés au scanner à deux,
/// sept ou quatorze mois, trente-deux passages en tout (Henry et al. 2025,
/// tableau 1 : la moyenne de tous les passages).
const fn henry(segment: Segment, mass: f32, along: f32, across: f32) -> SegmentMass {
    SegmentMass {
        segment,
        mass,
        along,
        across,
        origin: Origin::Measured,
    }
}

/// La tête, en pour cent de l'animal à jeun : coupée à l'atlas et pesée, de
/// 5,0 à 6,3 % selon le lot chez vingt-quatre jeunes Mérinos et croisés de
/// 26 à 33 kg (Gharaybeh et al. 1969, appendice 1 : 1,5 à 1,8 kg). Celle
/// d'un adulte pèse sans doute un peu moins de sa part.
const HEAD: f32 = 5.6;

/// Le doigt de derrière, du boulet au sol (Henry et al. 2025, tableau 1).
const HIND_DIGIT: f32 = 0.4;

/// Le tronc : ce qui reste de l'animal, les autres parties ôtées.
const TRUNK: f32 = 100.0
    - (as_the_horse(1).mass + HEAD + as_the_horse(3).mass)
    - 2.0
        * (as_the_horse(4).mass
            + as_the_horse(5).mass
            + as_the_horse(6).mass
            + as_the_horse(7).mass
            + as_the_horse(8).mass)
    - 2.0 * (6.4 + 1.0 + 0.6 + HIND_DIGIT);

/// Les masses des parties du corps du mouton, en pour cent de l'animal (un
/// morceau de patte : celui d'un seul côté), dans l'ordre de [`WARMBLOOD`].
///
/// La cuisse, la jambe, le canon et le doigt de derrière sont mesurés sur
/// le mouton, ainsi que la tête. La queue, l'encolure et la patte de devant
/// gardent la part qu'elles ont chez le cheval, et le tronc est ce qui
/// reste : 61 % (65 % chez le cheval, dont la cuisse est moitié moins
/// lourde ; le bassin, que l'article pèse à part, 5,5 %, est ici dans le
/// tronc). L'origine dit d'où vient la masse : le centre de gravité du
/// tronc, de la tête et du doigt de derrière reste celui du cheval.
pub const MASSES: [SegmentMass; 13] = [
    SegmentMass {
        mass: TRUNK,
        origin: Origin::Derived,
        ..WARMBLOOD[0]
    },
    as_the_horse(1),
    SegmentMass {
        mass: HEAD,
        origin: Origin::Measured,
        ..WARMBLOOD[2]
    },
    as_the_horse(3),
    as_the_horse(4),
    as_the_horse(5),
    as_the_horse(6),
    as_the_horse(7),
    as_the_horse(8),
    henry(Segment::Thigh, 6.4, 0.380, 0.042),
    henry(Segment::Crus, 1.0, 0.402, -0.021),
    henry(Segment::Metatarsus, 0.6, 0.368, -0.057),
    SegmentMass {
        mass: HIND_DIGIT,
        origin: Origin::Measured,
        ..WARMBLOOD[12]
    },
];

/// Une vertèbre avec le disque qui la suit, en millimètres : le corps mesuré
/// dessous puis dessus, et le disque (Wilke, Kettler, Wenger et Claes 1997,
/// « Anatomy of the sheep spine and its comparison to the human spine »,
/// *The Anatomical Record* 247, p. 542-555, tableaux 2 et 6 : cinq brebis
/// Mérinos adultes).
const fn vertebra(ventral: f32, dorsal: f32, disc: f32) -> f32 {
    (ventral + dorsal) / 2.0 + disc
}

/// L'axis sans sa dent, qui entre dans l'atlas : son corps mesuré dessus.
const AXIS: f32 = 46.8;

/// L'atlas, du crâne à l'axis. Les tableaux commencent à l'axis : posé aux
/// trois quarts de son corps, à relire sur une planche d'anatomie.
const ATLAS: f32 = 0.75 * AXIS;

/// Les vertèbres du cou, de l'atlas à la septième.
pub const CERVICAL_LENGTHS: [f32; CERVICAL] = [
    ATLAS,
    AXIS + 6.7,
    vertebra(44.6, 45.5, 6.9),
    vertebra(44.3, 43.8, 7.2),
    vertebra(40.3, 39.6, 6.8),
    vertebra(34.2, 33.8, 7.2),
    vertebra(26.6, 27.0, 5.3),
];

/// Les vertèbres du dos.
pub const THORACIC_LENGTHS: [f32; THORACIC] = [
    vertebra(24.0, 26.8, 4.5),
    vertebra(25.1, 26.0, 3.3),
    vertebra(26.1, 26.5, 2.8),
    vertebra(25.6, 26.0, 2.7),
    vertebra(25.0, 26.1, 2.6),
    vertebra(24.3, 25.2, 2.6),
    vertebra(24.3, 25.5, 2.6),
    vertebra(25.2, 26.1, 2.7),
    vertebra(26.2, 27.9, 2.8),
    vertebra(27.1, 28.9, 3.0),
    vertebra(28.9, 30.5, 3.2),
    vertebra(30.1, 31.9, 3.7),
    vertebra(32.4, 34.3, 4.3),
];

/// Les vertèbres des reins. Le disque qui suit la dernière n'est pas dans
/// les tableaux : on lui donne celui d'avant.
pub const LUMBAR_LENGTHS: [f32; LUMBAR] = [
    vertebra(35.0, 37.0, 4.4),
    vertebra(36.5, 38.7, 4.2),
    vertebra(37.2, 40.2, 4.5),
    vertebra(37.6, 41.1, 4.3),
    vertebra(39.7, 41.5, 4.5),
    vertebra(39.4, 41.6, 4.5),
    vertebra(34.4, 36.2, 4.5),
];

/// La forme du cou au repos, du crâne à la première vertèbre du dos : l'angle
/// que font deux vertèbres voisines, de C2–C3 à C6–C7, sur des radios de
/// profil de cous posés sans effort (vingt brebis Mérinos de deux ans,
/// 64,6 kg ; Kandziora et al. 2001, « Comparison between sheep and human
/// cervical spines », *Spine* 26, p. 1028-1037, tableau 3, position neutre).
/// Le cou se relève de 45° en tout, dont la moitié à sa base. Ce sont des
/// cous sans muscles ni tête à porter : la forme que les os et les ligaments
/// prennent seuls. Les trois autres articulations n'y sont pas mesurées :
/// posées droites.
///
/// Sur une planche d'anatomie d'un mouton qui porte la tête haute (Barone,
/// tome 2, planche 29, le cou de profil), on lit la même courbure de l'axis
/// à la septième vertèbre, une cinquantaine de degrés, et en plus 45°
/// environ entre la septième et la première du dos : le cou y monte presque
/// à la verticale. Avec cette articulation posée droite, la forme d'ici est
/// celle d'un mouton qui porte la tête basse, devant lui.
pub const NECK_REST: [f32; CERVICAL + 1] = [0.0, 0.0, -1.0, 4.7, 7.6, 11.0, 22.8, 0.0];

/// Le calcanéum de la brebis Shetland, et son canon de derrière, l'os seul
/// (Davis 1996, tableau 2), en millimètres.
const CALCANEUM: f32 = 52.4;
const METATARSAL_BONE: f32 = 121.4;

/// Les doigts du mouton.
///
/// La première phalange fait 0,29 fois l'os du canon de devant et 0,28 fois
/// celui de derrière, à huit mois comme à maturité (Cake, Boyce, Gardner,
/// Hopkins et Pethick 2007, *Australian Journal of Experimental
/// Agriculture* 47:1128-1136, lu sur ses figures 2 et 3). Chez trente brebis
/// Karagouniko de plus de deux ans, elle mesure 38,6 à 39,0 mm devant et
/// 37,7 à 38,6 mm derrière : la même à trois centièmes près, et c'est celle
/// de devant qui sert ici aux deux pattes. La deuxième mesure 24,0 à
/// 24,5 mm (0,63 fois la première) ; la troisième, 31,4 à 34,3 mm le long de
/// la sole, 22,9 à 23,6 mm sur son dos et 18,5 à 18,7 mm de haut à son
/// apophyse (Chatzis, Katsoulos, Grivas, Sideri, Valasi et Pourlis 2025,
/// « A morphometric analysis of the digital bones in Karagouniko sheep and
/// Hellenic goat », *Ruminants* 5(2):13, tableau 4).
///
/// L'onglon autour d'elle, chez 180 brebis de deux ans de six races, jamais
/// parées : du bourrelet à la pointe 38,5 à 48,9 mm, dont 27 à 35 mm
/// seulement jusqu'au vif ; la pointe est donc faite d'un bon centimètre de
/// corne seule ; la sole est longue de 54 à 66 mm et épaisse de 3 à 5 mm, le
/// talon haut de 22 à 27 mm (Azarpajouh, Marchewka, Segura Correa et
/// Calderón Díaz 2018, « Anatomical characterization of hoof growth pattern
/// in six Iranian sheep breeds and its possible implication for trimming
/// recommendations », *Tropical Animal Health and Production*, tableau 1).
/// Le devant de l'onglon fait avec le sol 45 à 54° au rapporteur chez de
/// jeunes Dorper et Santa Inês de 30 à 35 kg (Nascimento et al. 2025,
/// « Hoof morphometry of Santa Inês and Dorper sheep raised in Northeastern
/// Brazil », *Ciência Animal Brasileira* 26:82022E, tableaux 2 et 3).
///
/// Posé à l'œil d'après ces mesures : le centre de l'articulation de la
/// troisième phalange, un peu en arrière et en dessous de son apophyse, à
/// 0,45 fois la première phalange du sol (l'os, le vif, la corne de la sole)
/// et à 0,9 fois en arrière du bout de l'onglon.
pub const DIGITS: Digits = Digits {
    first: 0.29,
    second: 0.63,
    third: (0.45, 0.9),
    origin: Origin::Measured,
};

/// Comment le mouton est bâti et se tient debout.
///
/// Mesuré : les longueurs des pattes, de l'omoplate et du bassin
/// ([`LONG_BONES`]) ; le calcanéum (Davis 1996) ; la longueur de chaque
/// vertèbre (Wilke et al. 1997, *The Anatomical Record*).
///
/// Personne n'a mesuré les angles d'un mouton à l'arrêt. Au pas, pendant
/// l'appui, le jarret va de 129 à 153° et le grasset de 106 à 140° (six
/// brebis sur un tapis, Diogo et al. 2021, *Frontiers in Veterinary Science*
/// 8:545708, tableau 1, mesures de profil) : debout, le jarret est posé dans
/// le haut de sa plage, à 150° (sur les photos de béliers arrêtés, il fait
/// de 145 à 155°), et le grasset, qu'on ne voit pas, prend l'angle qu'il
/// faut pour que la cuisse et la jambe tiennent entre la hanche et le
/// jarret. Le coude reste sous sa butée.
///
/// Déduit des mêmes tableaux : la place des vertèbres sous la ligne du
/// dessus. Le garrot est le bout des apophyses épineuses les plus longues
/// (la troisième du dos : 81 mm, couchée de 39° vers l'arrière), 8 cm
/// au-dessus du milieu de sa vertèbre ; celles des reins font 3 cm. La
/// première vertèbre du dos se trouve ainsi 9 cm en avant du garrot et 12 cm
/// plus bas chez ces brebis, pour une poitrine de 35 cm environ, que
/// l'article ne donne pas. Le canon de derrière, du jarret au boulet, est
/// l'os et ce que le calcanéum a sous l'articulation (quatre dixièmes de sa
/// longueur, à l'œil).
///
/// Lu sur des planches d'anatomie (Barone, *Anatomie comparée des
/// mammifères domestiques*, Vigot), des dessins et non des mesures, à
/// quelques degrés et quelques centièmes près :
///
/// - sur le squelette du mouton debout, de profil (tome 1, édition de 1986,
///   planche 10) : de la pointe de la hanche à la pointe de la fesse, le
///   bassin descend de 26 à 29° (25° chez la chèvre de la même planche), et
///   la pointe de la fesse est à la hauteur de la hanche ; la hanche y est à
///   0,82 fois la hauteur au garrot, et le squelette d'ici y retombe ;
/// - sur le bassin d'une chèvre vu de profil (tome 2, 4e édition,
///   planche 119) : la hanche est aux 64 centièmes de la ligne qui va de la
///   pointe de la hanche à la pointe de la fesse, et à 19 centièmes de sa
///   longueur en dessous ; le dessus de la croupe est au quart, en arrière
///   de la pointe de la hanche.
///
/// La pente de l'omoplate (32° sur la verticale, de l'épaule au milieu de
/// son bord du haut) est posée à l'œil, puis recoupée par une mesure : au
/// pas, l'angle que font l'angle crânial de l'omoplate, l'acromion et
/// l'épicondyle du bras va de 122 à 134° chez quatorze brebis Santa Inês
/// (Faria et al. 2014, « Kinematic analysis of forelimb and hind limb joints
/// in clinically healthy sheep », *BMC Veterinary Research* 10:294,
/// tableau 1). Sur l'os, l'angle crânial est à 19° de l'axe de l'omoplate
/// (Barone, tome 1, planche 237) : mesuré de la même façon, le squelette
/// d'ici fait 133° environ. Les squelettes debout dessinés par Barone ont
/// l'omoplate plus droite (11° chez le mouton, 22° chez la chèvre) : ce
/// sont des dessins, la mesure passe avant.
///
/// Sur la tête osseuse du mouton de profil (tome 1, planche 39), le condyle
/// du crâne, où il s'articule avec l'atlas, est de 0,13 à 0,18 fois la
/// longueur du crâne sous le dessus de la nuque : 0,15 ici. Sur le pied de la
/// chèvre de profil (planche 413), le calcanéum fait 0,36 fois ce qui sépare
/// le jarret du boulet, et sa pointe est à 0,57 fois sa longueur au-dessus
/// de l'articulation et à 0,55 en arrière : les réglages d'ici (0,37 ; 0,6
/// et 0,5), posés d'abord à l'œil, s'y retrouvent.
///
/// La pente du paturon n'est plus posée : elle vient des os des doigts
/// ([`DIGITS`]).
///
/// Le reste est posé à l'œil, faute de mesure, et se règle sur les planches
/// où le squelette est dessiné sur l'animal : la pente de la face et du
/// sacrum, la place du haut de l'omoplate sous le garrot et la hauteur de la
/// pointe de la hanche.
pub const BUILD: Build = Build {
    bones: LONG_BONES,
    cervical: &CERVICAL_LENGTHS,
    thoracic: &THORACIC_LENGTHS,
    lumbar: &LUMBAR_LENGTHS,
    neck_rest: &NECK_REST,
    elbow: 140.0,
    hock: 150.0,
    digits: DIGITS,
    scapula: 32.0,
    face: 40.0,
    sacrum: 15.0,
    pelvis: 27.0,
    heel: CALCANEUM / (METATARSAL_BONE + 0.4 * CALCANEUM),
    shoulder_point: 0.12,
    scapula_top: (0.12, 0.12),
    column_at_withers: 0.24,
    column_at_croup: 0.13,
    first_thoracic: (0.25, 0.34),
    hip_point: 0.13,
    croup: 0.25,
    hip: (0.64, 0.19),
    nape: 0.15,
};

/// La tête du mouton de profil, en parts de sa longueur : le long de la
/// ligne qui va de la nuque au bout du nez, puis en travers (vers la ganache
/// en positif, vers le front en négatif).
///
/// Lue sur la tête osseuse du mouton vue de côté, avec sa mâchoire (Barone,
/// *Anatomie comparée des mammifères domestiques*, tome 1, édition de 1986,
/// planche 39) : un dessin et non une mesure, à un ou deux centièmes près,
/// avec un centième de peau par-dessus l'os. Sur cette planche :
///
/// - le toit du crâne monte de la nuque au sommet du front (0,25 au-dessus
///   de la ligne, à 0,28 de la nuque), et le chanfrein en redescend tout
///   droit jusqu'au bout des os du nez (0,10 au-dessus de la ligne, à
///   0,79) ; quand la face penche de 40 à 47° sous l'horizontale, ce toit
///   est à plat, à la hauteur de la nuque ;
/// - le bord du bas de la mâchoire est au plus bas à 0,34 sous la ligne, à
///   0,46 de la nuque ; son angle est à 0,31 sous la ligne, à 0,23 ;
/// - la tête est la plus haute au tiers de sa longueur : 0,60, du front à
///   la ganache ; au bout du museau il en reste 0,18 ;
/// - la charnière de la mâchoire est à 0,25 de la nuque et à 0,07 sous la
///   ligne, neuf centièmes au-dessus de la rangée des dents du haut (0,15 à
///   0,17 sous la ligne) : toute la mâchoire du bas, joue comprise, tourne
///   autour d'elle ;
/// - le conduit de l'oreille est à 0,15 de la nuque et à 0,08 sous la ligne ;
/// - la bosse qui porte la corne est à 0,20 de la nuque, sur le toit du
///   crâne : le devant de la base d'une corne est posé un peu en arrière du
///   sommet du front, et sa base s'étend de là vers la nuque.
///
/// L'œil est placé par une mesure : sur 48 crânes de brebis Xisqueta, son
/// orbite fait 39,1 mm de large et son devant est à 154,5 mm du bout du
/// museau, pour un crâne de 265,5 mm (Parés-Casanova, Kamal et Jordana
/// 2010, « On biometrical aspects of the cephalic anatomy of Xisqueta
/// sheep », *International Journal of Morphology* 28:347-351, tableau I) :
/// son milieu est donc à 0,345 de la nuque. La planche le dessine à 0,31, et
/// 0,115 au-dessus de la ligne. La même table donne l'orbite haute de
/// 36,9 mm : 0,147 sur 0,139 fois la longueur du crâne ; l'ouverture entre
/// les paupières, plus petite que l'os, est posée à l'œil. La pupille du
/// mouton est ovale et se ferme en fente horizontale (König et Liebich,
/// chapitre 17).
///
/// L'encolure s'y attache comme sur le mouton debout de la planche 10, où le
/// corps est dessiné autour du squelette : son dessus arrive sur le dessus
/// du crâne, en arrière du front, et son dessous part de sous l'angle de la
/// ganache ; juste derrière la tête, l'encolure y est aussi épaisse que la
/// tête est haute.
///
/// La mâchoire du bas s'ouvre de 56,6 ± 7,9 mm aux incisives, sous
/// anesthésie, chez cinq Mérinos adultes (Matsuura, Miyamoto, Kurita et Goss
/// 2006, *Journal of Oral and Maxillofacial Surgery* 64:1517-1525,
/// tableau 4) ; de l'arrière de son condyle aux incisives, elle mesure
/// 185,1 mm chez huit béliers Romanov (İşbilir et Güzel 2023, *Anatomia,
/// Histologia, Embryologia* 52:742-751, tableau 2) : elle tourne donc de
/// 17,6° au plus. Ce ne sont pas les mêmes animaux ; un bâillement ou un
/// bêlement restent en dessous.
///
/// Dans la bouche : en haut, pas d'incisives ni de canines, un bourrelet
/// leur fait face ; en bas, la canine a pris la forme d'une incisive et s'est
/// jointe aux trois autres, quatre dents de chaque côté ; la lèvre du haut
/// est fendue (König et Liebich, *Veterinary Anatomy of Domestic Animals*,
/// 7e édition, chapitre 8). Sur la planche 39, la pointe des incisives du
/// bas est à 0,98 de la nuque et 0,06 sous la ligne, le bord de l'os
/// incisif, qui porte le bourrelet, à 0,99 et 0,03.
///
/// Le relief de la tête vient aussi de la planche 39 : le tubercule facial,
/// au-dessus de la quatrième dent jugale (comme le disent König et Liebich,
/// chapitre 2 : chez les ruminants, la crête faciale commence par lui et
/// file vers l'arrière en ligne rugueuse), à 0,57 de la nuque et 0,05 sous
/// la ligne ; la crête et le bord du bas de l'arcade zygomatique jusqu'au-
/// dessus de la charnière ; le rebord de l'orbite ; la fosse larmière, devant
/// l'orbite, à 0,435. Le masséter part de la crête et du tubercule, et
/// s'attache à la branche montante et au bord du bas de la mandibule ; son
/// bord de devant, qui descend du tubercule vers l'arrière jusque sous la
/// dernière molaire, est posé d'après la planche et la place des dents.
///
/// Le bord du haut de la mâchoire du bas passe un rien au-dessus du bord du
/// bas du haut de la tête (2 à 3 millièmes de la tête), sauf au coin de la
/// bouche : elle glisse sous lui, et rien ne s'ouvre entre les deux.
///
/// Posés à l'œil, faute d'os ou de mesure : le nez en avant des os, les
/// lèvres et le menton, le naseau, le coin de la bouche, la racine de
/// l'oreille (au-dessus de son conduit), l'épaisseur du bourrelet, la
/// langue (elle est au-dessus du bord de la mâchoire, comme le haut des
/// incisives : on ne les voit que la bouche ouverte), le nez nu et ce qui se
/// retrousse de la lèvre du haut (elle couvre le bourrelet).
pub const SKULL: Skull = Skull {
    outline: &[
        (-0.012, -0.010),
        (0.030, -0.085),
        (0.100, -0.200),
        (0.200, -0.240),
        (0.280, -0.265),
        (0.370, -0.232),
        (0.545, -0.180),
        (0.720, -0.128),
        (0.880, -0.085),
        (0.965, -0.068),
        (1.000, 0.000),
        (0.995, 0.070),
        (0.960, 0.115),
        (0.834, 0.180),
        (0.669, 0.272),
        (0.503, 0.343),
        (0.330, 0.335),
        (0.228, 0.325),
        (0.185, 0.225),
        (0.120, 0.170),
        (0.030, 0.100),
    ],
    height: 0.60,
    muzzle: 0.18,
    eye: (0.345, -0.115),
    eye_opening: (0.105, 0.07),
    jaw_hinge: (0.246, 0.068),
    ear: (0.130, -0.050),
    nostril: (0.950, -0.015),
    mouth: [(0.990, 0.040), (0.800, 0.115)],
    mandible: &[
        (0.246, 0.050),
        (0.200, 0.110),
        (0.185, 0.225),
        (0.228, 0.325),
        (0.330, 0.335),
        (0.503, 0.343),
        (0.669, 0.272),
        (0.834, 0.180),
        (0.960, 0.115),
        (0.995, 0.070),
        (0.985, 0.042),
        (0.900, 0.073),
        (0.800, 0.115),
        (0.620, 0.145),
        (0.450, 0.160),
        (0.330, 0.105),
    ],
    gape: 17.6,
    upper: &[
        (-0.012, -0.010),
        (0.030, -0.085),
        (0.100, -0.200),
        (0.200, -0.240),
        (0.280, -0.265),
        (0.370, -0.232),
        (0.545, -0.180),
        (0.720, -0.128),
        (0.880, -0.085),
        (0.965, -0.068),
        (1.000, 0.000),
        (0.990, 0.040),
        (0.900, 0.075),
        (0.800, 0.115),
        (0.620, 0.148),
        (0.450, 0.163),
        (0.330, 0.108),
        (0.246, 0.050),
        (0.150, 0.100),
        (0.030, 0.100),
    ],
    incisors: &[(0.952, 0.076), (0.979, 0.026), (0.973, 0.072)],
    pad: &[
        (0.988, 0.006),
        (0.984, 0.028),
        (0.935, 0.040),
        (0.940, 0.018),
    ],
    tongue: &[
        (0.945, 0.040),
        (0.800, 0.082),
        (0.620, 0.118),
        (0.480, 0.130),
        (0.470, 0.095),
        (0.620, 0.072),
        (0.800, 0.040),
        (0.930, 0.014),
    ],
    nose: &[
        (0.950, -0.071),
        (0.985, -0.045),
        (1.001, 0.000),
        (0.992, 0.038),
        (0.962, 0.030),
        (0.935, -0.020),
    ],
    lip: [
        (0.992, 0.040),
        (0.925, 0.0655),
        (0.920, 0.018),
        (0.998, 0.004),
    ],
    horn: (0.290, -0.262),
    throat: (0.170, 0.360),
    crown: (0.120, -0.210),
    crest: &[
        (0.567, 0.051),
        (0.496, 0.064),
        (0.432, 0.073),
        (0.366, 0.053),
        (0.296, 0.042),
        (0.226, 0.038),
    ],
    masseter: &[
        (0.567, 0.053),
        (0.530, 0.194),
        (0.494, 0.329),
        (0.461, 0.338),
        (0.330, 0.320),
        (0.234, 0.311),
        (0.208, 0.266),
        (0.195, 0.172),
        (0.222, 0.084),
        (0.226, 0.038),
        (0.296, 0.042),
        (0.366, 0.053),
        (0.432, 0.073),
        (0.496, 0.064),
    ],
    orbit: [
        (0.389, -0.122),
        (0.304, -0.205),
        (0.235, -0.108),
        (0.320, -0.025),
    ],
    lacrimal: (0.435, -0.115),
};

// Ce que les tableaux disent du mouton, vérifié dès la compilation : dans
// chaque patte le segment du bas est plus long que celui du haut, l'omoplate
// plus longue que le bras, le canon de derrière plus long que celui de
// devant, et l'avant porte plus que l'arrière.
const _: () = {
    assert!(LONG_BONES.radius > LONG_BONES.humerus);
    assert!(LONG_BONES.scapula > LONG_BONES.humerus);
    assert!(LONG_BONES.tibia > LONG_BONES.femur);
    assert!(LONG_BONES.metatarsal > LONG_BONES.metacarpal);
    assert!(FORE_LOAD > 0.5 && FORE_LOAD < 1.0);
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Vec2;
    use crate::template::{Bend, cut, smooth};

    #[test]
    fn the_head_is_as_tall_as_the_plate_of_the_skull_draws_it() {
        let outline: Vec<Vec2> = SKULL
            .outline
            .iter()
            .map(|&(part, below)| Vec2::new(part, below))
            .collect();
        let head = smooth(&outline, 8);
        let height = |part: f32| {
            cut(&head, Vec2::new(part, 0.0), Vec2::new(0.0, 1.0))
                .map_or(0.0, |(top, bottom)| bottom - top)
        };
        let (mut tallest, mut place) = (0.0, 0.0);
        for part in 15..=60 {
            let here = height(part as f32 / 100.0);
            if here > tallest {
                (tallest, place) = (here, part as f32 / 100.0);
            }
        }
        // Six dixièmes de sa longueur, au tiers ; moins de deux dixièmes au
        // bout du museau.
        assert!((tallest - SKULL.height).abs() < 0.012, "{tallest}");
        assert!((0.25..=0.45).contains(&place), "{place}");
        assert!(
            (height(0.96) - SKULL.muzzle).abs() < 0.012,
            "{}",
            height(0.96)
        );
        // Le contour va de la nuque au bout du nez, où il touche la ligne.
        assert!(SKULL.outline.contains(&(1.0, 0.0)));
        // La charnière est neuf centièmes au-dessus des dents, que la
        // bouche fermée continue ; l'œil est au-dessus de la ligne.
        assert!(SKULL.jaw_hinge.1 < SKULL.mouth[1].1 && SKULL.eye.1 < 0.0);
    }

    fn sums(names: std::ops::RangeInclusive<usize>) -> (f32, f32) {
        JOINTS[names]
            .iter()
            .fold((0.0, 0.0), |(flexion, extension), joint| {
                (flexion + joint.flexion, extension + joint.extension)
            })
    }

    fn index(name: &str) -> usize {
        JOINTS.iter().position(|joint| joint.name == name).unwrap()
    }

    fn close(sum: (f32, f32), flexion: f32, extension: f32) -> bool {
        (sum.0 - flexion).abs() < 0.005 && (sum.1 - extension).abs() < 0.005
    }

    #[test]
    fn the_sheep_column_runs_from_the_skull_to_the_sacrum_bone_after_bone() {
        // Un crâne, vingt-sept vertèbres et le sacrum : vingt-huit
        // articulations, chacune repartant de l'os où finit la précédente.
        assert_eq!(JOINTS.len(), CERVICAL + THORACIC + LUMBAR + 1);
        assert_eq!(SPINE.joints().len(), JOINTS.len());
        for pair in JOINTS.windows(2) {
            let (_, tail) = pair[0].name.split_once('–').unwrap();
            let (head, _) = pair[1].name.split_once('–').unwrap();
            assert_eq!(tail, head);
            assert!(pair[0].region as usize <= pair[1].region as usize);
        }
        let count = |region| JOINTS.iter().filter(|joint| joint.region == region).count();
        assert_eq!(count(Region::Poll), 2);
        assert_eq!(count(Region::Neck), CERVICAL - 1);
        assert_eq!(count(Region::Back), THORACIC - 1);
        assert_eq!(count(Region::Loins), LUMBAR);
        assert_eq!(count(Region::Pelvis), 1);
    }

    #[test]
    fn the_sheep_column_adds_up_to_the_sums_of_its_table() {
        // Flexion puis extension, en degrés, d'après les tableaux 1 et 2.
        assert!(close(sums(index("C2–C3")..=index("C6–C7")), 34.31, 38.75));
        assert!(close(sums(index("T1–T2")..=index("T12–T13")), 30.16, 38.93));
        assert!(close(sums(index("L1–L2")..=index("L6–L7")), 24.58, 30.56));
        // Du garrot à la dernière lombaire, puis les vingt-six mesurées.
        assert!(close(sums(index("T1–T2")..=index("L6–L7")), 57.87, 74.37));
        assert!(close(sums(index("C1–C2")..=index("L6–L7")), 123.96, 145.73));
        // Et ce que chaque région peut donner.
        let neck = SPINE.range(Region::Neck);
        assert!(close((neck.flexion, neck.extension), 41.13, 46.00));
        let loins = SPINE.range(Region::Loins);
        assert!(close((loins.flexion, loins.extension), 27.71, 35.44));
    }

    #[test]
    fn every_sheep_joint_keeps_its_slack_within_its_limit() {
        for joint in &JOINTS {
            assert!(
                joint.flexion > 0.0 && joint.extension > 0.0,
                "{}",
                joint.name
            );
            assert!((0.0..=joint.flexion).contains(&joint.slack_flexion));
            assert!((0.0..=joint.extension).contains(&joint.slack_extension));
        }
    }

    #[test]
    fn the_sheep_pelvis_follows_the_law_of_its_article() {
        let law = 28.913 * PELVIS_MASS.powf(-0.146);
        assert!((law - LUMBOSACRAL).abs() < 0.05);
        // Sa flexion est celle d'une lombaire ordinaire ; le reste est de
        // l'extension, plus ample qu'à aucune lombaire.
        let (lumbar, _) = sums(index("L1–L2")..=index("L6–L7"));
        assert!((lumbar / 6.0 - LUMBOSACRAL_FLEXION).abs() < 0.05);
        let pelvis = SPINE.range(Region::Pelvis);
        assert!((pelvis.flexion + pelvis.extension - LUMBOSACRAL).abs() < 1e-4);
        let widest = JOINTS[index("L1–L2")..=index("L6–L7")]
            .iter()
            .fold(0.0_f32, |most, joint| most.max(joint.extension));
        assert!(pelvis.extension > widest);
    }

    #[test]
    fn a_sheep_lowers_its_head_from_the_base_of_its_neck_first() {
        // Cinq degrés de flexion tiennent dans les zones neutres de
        // l'encolure : la plus grande part va à C6–C7, la plus lâche.
        let angles: Vec<f32> = SPINE
            .angles(&Bend {
                neck: -5.0,
                ..Bend::default()
            })
            .collect();
        let base = angles[index("C6–C7")];
        for (joint, angle) in JOINTS.iter().zip(&angles) {
            if joint.region == Region::Neck {
                assert!(*angle < 0.0 && *angle >= base, "{}", joint.name);
            } else {
                assert_eq!(*angle, 0.0, "{}", joint.name);
            }
        }
        assert!((angles.iter().sum::<f32>() + 5.0).abs() < 1e-4);
    }

    #[test]
    fn a_sheep_back_is_stiffer_than_its_loins_joint_for_joint() {
        let back = SPINE.range(Region::Back);
        let loins = SPINE.range(Region::Loins);
        let per_back_joint = (back.flexion + back.extension) / (THORACIC - 1) as f32;
        let per_loin_joint = (loins.flexion + loins.extension) / LUMBAR as f32;
        assert!(per_back_joint < per_loin_joint);
    }

    #[test]
    fn the_sheep_limb_joints_match_their_published_ranges() {
        // L'amplitude que l'article donne pour chacune, au degré près.
        for (hinge, range) in [
            (SHOULDER, 56.0),
            (ELBOW, 110.0),
            (CARPUS, 150.0),
            (HIP, 89.0),
            (STIFLE, 100.0),
            (HOCK, 129.0),
        ] {
            assert!(hinge.flexed < hinge.extended && hinge.extended < 180.0);
            assert!((hinge.range() - range).abs() <= 1.0);
        }
    }

    #[test]
    fn the_sheep_vertebrae_add_up_to_the_measured_columns() {
        let sum = |lengths: &[f32]| lengths.iter().sum::<f32>();
        let (neck, back, loins) = (
            sum(&CERVICAL_LENGTHS),
            sum(&THORACIC_LENGTHS),
            sum(&LUMBAR_LENGTHS),
        );
        // Les sommes des tableaux, en millimètres : corps et disques.
        assert!((back - 393.8).abs() < 0.1, "{back}");
        assert!((loins - 298.95).abs() < 0.1, "{loins}");
        assert!((neck - ATLAS - 276.75).abs() < 0.1, "{neck}");
        // Les reins font plus des deux cinquièmes du dos et des reins, et le
        // cou près de la moitié de leur longueur.
        assert!((loins / (back + loins) - 0.432).abs() < 0.002);
        assert!((neck / (back + loins) - 0.45).abs() < 0.005);
        // Du crâne au garrot les vertèbres raccourcissent, puis elles
        // s'allongent jusqu'aux reins.
        assert!(
            CERVICAL_LENGTHS[1..]
                .windows(2)
                .all(|pair| pair[1] < pair[0])
        );
        assert!(
            THORACIC_LENGTHS[6..]
                .windows(2)
                .all(|pair| pair[1] > pair[0])
        );
        assert!(LUMBAR_LENGTHS[..5].windows(2).all(|pair| pair[1] > pair[0]));
        let shortest = THORACIC_LENGTHS.iter().copied().fold(f32::MAX, f32::min);
        assert!(CERVICAL_LENGTHS.iter().all(|length| *length > shortest));
        assert!(LUMBAR_LENGTHS.iter().all(|length| *length > shortest));
    }

    #[test]
    fn the_sheep_table_names_the_segments_of_the_horse_and_adds_up_to_the_animal() {
        use crate::template::{WARMBLOOD_BODY, total_mass};
        assert!((total_mass(&WARMBLOOD) - HORSE_PARTS).abs() < 0.05);
        for (sheep, horse) in MASSES.iter().zip(&WARMBLOOD) {
            assert_eq!(sheep.segment, horse.segment);
            assert!(sheep.mass > 0.0 && (0.0..=1.0).contains(&sheep.along));
        }
        assert!((total_mass(&MASSES) - 100.0).abs() < 1e-3);
        // Une patte de derrière : 8,4 % de l'animal (Henry et al. 2025), plus
        // que chez le cheval (5,9 %) ; le tronc, 61 %.
        let hind: f32 = MASSES[9..].iter().map(|part| part.mass).sum();
        assert!((hind - 8.4).abs() < 1e-4);
        let of_the_horse: f32 = WARMBLOOD[9..].iter().map(|part| part.mass).sum();
        assert!((100.0 * of_the_horse / WARMBLOOD_BODY - 5.9).abs() < 0.05);
        assert!((MASSES[0].mass - 60.8).abs() < 0.05);
    }

    #[test]
    fn what_is_weighed_on_the_sheep_says_so() {
        let measured: Vec<Segment> = MASSES
            .iter()
            .filter(|part| part.origin == Origin::Measured)
            .map(|part| part.segment)
            .collect();
        assert_eq!(
            measured,
            [
                Segment::Head,
                Segment::Thigh,
                Segment::Crus,
                Segment::Metatarsus,
                Segment::HindDigit
            ]
        );
        assert_eq!(MASSES[0].origin, Origin::Derived);
        // Le centre de gravité de la cuisse est aux 38 centièmes de l'os, un
        // peu en avant de lui.
        let thigh = MASSES[9];
        assert!((thigh.along - 0.38).abs() < 1e-6 && thigh.across > 0.0);
    }
}
