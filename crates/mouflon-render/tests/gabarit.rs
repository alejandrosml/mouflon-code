//! Un animal dessiné d'après le gabarit : le moteur lit son dessin, y
//! trouve chaque partie et chaque articulation, et l'anime comme les
//! autres.

use std::path::Path;
use std::sync::Arc;

use mouflon_core::template::{
    Body, Coat, Ear, Fleece, Flesh, Measures, Stance, Udder, drawing, sheep,
};
use mouflon_core::{
    Appearance, Input, Pet, PoseSignals, Rect, Screen, TICK, Vec2, World, load_pet,
};
use mouflon_render::animate::pose;
use mouflon_render::display::Command;
use mouflon_render::{DisplayList, Frame, Part, PetArt, Rig, Style, paint_pet};

/// Un bélier de 72 cm au garrot, en laine.
const RAM: Measures = Measures {
    withers: 72.0,
    croup: 73.0,
    chest_depth: 37.0,
    body_length: 87.5,
    head_length: 27.0,
    poll: 68.5,
    tail_length: 21.0,
    carpus: 20.8,
    fore_fetlock: 6.5,
    hock: 23.9,
    hind_fetlock: 6.5,
};

const FLESH: Flesh = Flesh {
    belly: 0.07,
    flank: 0.04,
    jaw: 0.66,
    muzzle: 0.25,
    forearm: [0.12, 0.069, 0.06],
    cannon: 0.046,
    gaskin: 0.097,
    breech: 0.076,
    hoof: 0.176,
    hoof_angle: 50.0,
    scrotum: Some((0.19, 0.27)),
    ear: Ear {
        length: 0.37,
        width: 0.42,
        carriage: 10.0,
        turn: 0.7,
    },
    sheath: Some((0.55, 0.06)),
    udder: None,
    horn: None,
    fleece: Some(Fleece {
        back: 0.135,
        belly: 0.11,
        breech: 0.11,
        chest: 0.11,
        neck: 0.11,
        tail: 0.03,
        legs: (0.375, 0.375),
        head: None,
        fibre: None,
        growth: None,
        regions: None,
    }),
};

const COAT: Coat = Coat {
    hair: [244, 238, 228],
    wool: [236, 222, 194],
    skin: [226, 180, 170],
    nose: [30, 27, 26],
    hoof: [44, 42, 40],
    horn: [150, 135, 110],
    iris: [178, 134, 72],
    ear: [226, 180, 170],
    spots: None,
};

fn drawn(flesh: &Flesh) -> (Stance, String) {
    let stance = Stance::new(&RAM, &sheep::BUILD, &sheep::SPINE).expect("un squelette");
    let body = Body::new(&stance, &RAM, &sheep::SKULL, flesh);
    let svg = drawing(&stance, &RAM, &body, &COAT);
    (stance, svg)
}

#[test]
fn the_engine_reads_every_part_and_joint_of_a_template_drawing() {
    let (stance, svg) = drawn(&FLESH);
    // Un dessin d'une centaine de kilo-octets, mèches de la toison
    // comprises : dix fois moins qu'un dessin fait à la main.
    assert!(svg.len() < 160 * 1024, "{} octets", svg.len());
    let rig = Rig::parse(svg.as_bytes()).expect("le dessin du gabarit");
    for part in [
        Part::Body,
        Part::Neck,
        Part::Head,
        Part::EarNear,
        Part::EarFar,
        Part::Eyes,
        Part::Pupils,
        Part::Jaw,
        Part::Lip,
        Part::Tail,
        Part::Sway1,
        Part::Sway2,
        Part::BodyUnder,
        Part::LegFrontNear,
        Part::LegFrontFar,
        Part::LegBackNear,
        Part::LegBackFar,
        Part::LegFrontNearLower,
        Part::LegFrontFarLower,
        Part::LegBackNearLower,
        Part::LegBackFarLower,
    ] {
        assert!(rig.has_part(part), "pas de « {} »", part.name());
        // Rangé comme le dit le contrat, sauf la tête, dessinée à part
        // par-dessus le corps, ce qui pend entre les pattes de derrière,
        // dessiné entre elles, la frange et le dessous du corps, dessinés
        // avant l'encolure.
        let parent = match part {
            Part::Head | Part::Sway1 | Part::Sway2 | Part::BodyUnder => None,
            _ => part.contract_parent(true),
        };
        assert_eq!(rig.parent(part), parent, "{}", part.name());
    }
    // Le dessin est en centimètres : le bélier en laine fait un peu moins
    // de 80 cm de haut, et son sol est au bas du dessin.
    let height = rig.bounds.height();
    assert!((77.0..81.0).contains(&height), "{height}");
    assert!((rig.ground.y - rig.bounds.max_y()).abs() < 0.3);
    // Chaque articulation est où le squelette la place, au-dessus du sol.
    let above = |part: Part| rig.ground.y - rig.pivot(part).y;
    for (part, joint) in [
        (Part::Neck, stance.neck_base),
        (Part::Head, stance.poll),
        (Part::LegFrontNear, stance.fore.elbow),
        (Part::LegFrontNearLower, stance.fore.carpus),
        (Part::LegBackNear, stance.hind.stifle),
        (Part::LegBackNearLower, stance.hind.hock),
        (Part::LegFrontFarLower, stance.fore.carpus),
        (Part::LegBackFarLower, stance.hind.hock),
    ] {
        assert!(
            (above(part) - f64::from(-joint.y)).abs() < 0.02,
            "{} à {:.2} du sol, au lieu de {:.2}",
            part.name(),
            above(part),
            -joint.y
        );
    }
    assert!(rig.pivot(Part::LegBackFar).x > rig.pivot(Part::LegBackNear).x);
    assert!(rig.pivot(Part::LegFrontFar).x < rig.pivot(Part::LegFrontNear).x);
}

#[test]
fn it_stands_on_its_hooves_and_grazes_with_its_muzzle_in_the_grass() {
    let (_, svg) = drawn(&FLESH);
    let rig = Rig::parse(svg.as_bytes()).expect("le dessin du gabarit");
    let h = rig.bounds.height();
    // Debout, le bas de chaque patte est sur la ligne du sol.
    for part in [
        Part::LegFrontNearLower,
        Part::LegFrontFarLower,
        Part::LegBackNearLower,
        Part::LegBackFarLower,
    ] {
        let low = rig.part_bounds(part).max_y();
        assert!(
            (low - rig.ground.y).abs() < 0.01 * h,
            "{} : à {:.2} du sol",
            part.name(),
            rig.ground.y - low
        );
    }
    // Il broute le museau dans l'herbe (à 2 % de sa hauteur près), devant
    // ses antérieurs.
    let muzzle = rig.muzzle.expect("le repère du museau");
    let grazing = pose(
        &rig,
        &PoseSignals {
            graze: 1.0,
            ..Default::default()
        },
        1.0,
        0.0,
    );
    // (La tête est dessinée à part : le moteur la remet sur l'encolure.)
    let mut head = grazing.part(Part::Head);
    let mut up = rig.parent(Part::Head);
    while let Some(parent) = up {
        head = grazing.part(parent) * head;
        up = rig.parent(parent);
    }
    let m = grazing.root * head * muzzle;
    assert!(
        (m.y - rig.ground.y).abs() < 0.02 * h,
        "museau à {:.1} du sol",
        rig.ground.y - m.y
    );
    assert!(m.x > rig.pivot(Part::LegFrontNearLower).x);
}

#[test]
fn its_fleece_stays_in_one_piece_when_the_head_goes_down() {
    let (_, svg) = drawn(&FLESH);
    let rig = Rig::parse(svg.as_bytes()).expect("le dessin du gabarit");
    // Le haut de la couture de l'encolure au tronc, devant le garrot, tel
    // que le dessin l'écrit.
    let mark = "id=\"pivot-neck-withers\" cx=\"";
    let rest = &svg[svg.find(mark).expect("la couture") + mark.len()..];
    let (x, rest) = rest.split_once("\" cy=\"").expect("cy");
    let (y, _) = rest.split_once('"').expect("la fin de cy");
    let withers = mouflon_render::kurbo::Point::new(x.parse().unwrap(), y.parse().unwrap());
    let poll = rig.pivot(Part::Head);
    let mut lowest = f64::MIN;
    for step in 0..=10 {
        let graze = f32::from(step as u8) / 10.0;
        let posed = pose(
            &rig,
            &PoseSignals {
                graze,
                ..Default::default()
            },
            1.0,
            0.0,
        );
        // L'encolure reste cousue au tronc devant le garrot, d'où part son
        // dessus, pendant que la nuque descend.
        let (neck, body) = (posed.part(Part::Neck), posed.part(Part::Body));
        let gap = (neck * withers - body * withers).hypot();
        assert!(gap < 1e-3, "ouverte de {gap:.4} au garrot (graze {graze})");
        let nape = neck * poll;
        assert!(nape.y >= lowest - 1e-6, "la nuque remonte (graze {graze})");
        lowest = nape.y;
        // Elle ne se retourne ni ne s'écrase.
        let [a, b, c, d, _, _] = neck.as_coeffs();
        let area = a * d - c * b;
        assert!(
            (0.4..2.5).contains(&area),
            "surface {area:.2} (graze {graze})"
        );
    }
    // La nuque est descendue de plus de la moitié de la hauteur au garrot.
    assert!(lowest - poll.y > 36.0, "{}", lowest - poll.y);
}

#[test]
fn its_fringe_sways_from_its_line_and_its_underside_moves_with_the_trunk() {
    use mouflon_render::kurbo::Vec2 as Offset;
    let (_, svg) = drawn(&FLESH);
    let rig = Rig::parse(svg.as_bytes()).expect("le dessin du gabarit");
    // La ligne d'où pend la frange, et un point quatre centimètres dessous.
    let line = rig.pivot(Part::Sway2);
    let below = line + Offset::new(0.0, 4.0);
    // Au repos, elle pend droit ; quand il court, son bas traîne vers
    // l'arrière (le dessin regarde à droite : vers la gauche) ; quand il
    // freine, il part vers l'avant.
    for (fleece, way) in [(0.0, 0.0), (0.4, -1.0), (-0.4, 1.0)] {
        let posed = pose(
            &rig,
            &PoseSignals {
                fleece,
                ..Default::default()
            },
            1.0,
            0.0,
        );
        let body = posed.part(Part::Body);
        let (fringe, under) = (posed.part(Part::Sway2), posed.part(Part::BodyUnder));
        // Le dessous du corps le suit, exactement.
        for point in [line, below, rig.pivot(Part::Neck)] {
            assert!((under * point - body * point).hypot() < 1e-9);
        }
        // La frange ne quitte pas sa ligne.
        for along in [-20.0, 0.0, 20.0] {
            let point = line + Offset::new(along, 0.0);
            assert!((fringe * point - body * point).hypot() < 1e-9);
        }
        let moved = fringe * below - body * below;
        if way == 0.0 {
            assert!(moved.hypot() < 1e-9, "{moved:?}");
        } else {
            assert!(moved.x * way > 1.0 && moved.y.abs() < 1e-6, "{moved:?}");
        }
    }
}

#[test]
fn the_fore_leg_of_an_animal_in_long_wool_pushes_the_fringe_it_walks_through() {
    use mouflon_render::kurbo::Point;
    let long = FLESH.fleece.map(|fleece| Fleece {
        back: 0.32,
        belly: 0.32,
        breech: 0.32,
        chest: 0.32,
        neck: 0.28,
        ..fleece
    });
    let (_, svg) = drawn(&Flesh {
        fleece: long,
        ..FLESH
    });
    let rig = Rig::parse(svg.as_bytes()).expect("le dessin en laine longue");
    // Derrière et devant l'antérieur qu'on voit, deux morceaux de la frange,
    // pendus à sa ligne ; la patte les touche à l'endroit que dit le dessin.
    let (behind, ahead) = (Part::Fringe3, Part::Fringe4);
    assert!(rig.has_part(behind) && rig.has_part(ahead) && rig.has_part(Part::Sway2));
    let level = rig.pivot(Part::Sway2).y;
    assert!(
        (rig.pivot(behind).y - level).abs() < 0.02 && (rig.pivot(ahead).y - level).abs() < 0.02
    );
    let mark = "<circle id=\"pivot-fringe-4-leg-front-near\" cx=\"";
    let rest = &svg[svg.find(mark).expect("le repère de la patte") + mark.len()..];
    let (x, rest) = rest.split_once("\" cy=\"").expect("cy");
    let (y, _) = rest.split_once('"').expect("la fin de cy");
    let at = Point::new(x.parse().expect("cx"), y.parse().expect("cy"));
    assert!(at.y > level + 3.0, "{at:?} {level}");
    // De combien une partie porte cet endroit vers l'avant du corps (dans le
    // dessin du gabarit, les mèches sont rangées à côté du corps : le moteur
    // les y remet).
    let carried = |posed: &mouflon_render::animate::PoseTransforms, part: Part| {
        ((posed.part(Part::Body).inverse() * posed.part(part)) * at).x - at.x
    };
    // Un pas entier : devant la patte, la frange n'est jamais en arrière
    // d'elle ; derrière, jamais en avant ; et la patte emporte chacune de
    // plusieurs centimètres, tour à tour.
    let (mut forward, mut backward) = (0.0_f64, 0.0_f64);
    for step in 0..48 {
        let signals = PoseSignals {
            walk: 1.0,
            gait_phase: std::f32::consts::TAU * step as f32 / 48.0,
            ..Default::default()
        };
        let posed = pose(&rig, &signals, 1.0, 0.0);
        let moved = carried(&posed, Part::LegFrontNear);
        let hanging = carried(&posed, Part::Sway2);
        let most = 0.6_f64.tan() * (at.y - level);
        let (back, front) = (carried(&posed, behind), carried(&posed, ahead));
        assert!(
            (front - hanging.max(moved).min(most)).abs() < 1e-6,
            "{step} {front}"
        );
        assert!(
            (back - hanging.min(moved).max(-most)).abs() < 1e-6,
            "{step} {back}"
        );
        forward = forward.max(front - hanging);
        backward = backward.max(hanging - back);
    }
    assert!(forward > 3.0 && backward > 3.0, "{forward} {backward}");
}

#[test]
fn a_ewe_and_a_shorn_animal_are_drawn_too() {
    let ewe = Flesh {
        scrotum: None,
        sheath: None,
        udder: Some(Udder {
            depth: 0.2,
            length: 0.23,
            teat: 0.07,
        }),
        ..FLESH
    };
    let (_, svg) = drawn(&ewe);
    let rig = Rig::parse(svg.as_bytes()).expect("le dessin de la brebis");
    assert!(rig.has_part(Part::Sway1));
    // Sans laine ni rien qui pende : un dessin plus bas, sans mèche.
    let shorn = Flesh {
        scrotum: None,
        sheath: None,
        fleece: None,
        ..FLESH
    };
    let (_, svg) = drawn(&shorn);
    let bare = Rig::parse(svg.as_bytes()).expect("le dessin sans laine");
    assert!(!bare.has_part(Part::Sway1) && !bare.has_part(Part::Sway2));
    assert!(bare.has_part(Part::BodyUnder));
    assert!(bare.bounds.height() < rig.bounds.height() - 3.0);
    assert!(bare.bounds.height() > 71.0);
}

#[test]
fn it_loads_lives_and_paints_like_any_other_animal() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pets/texel/pet.toml");
    let mut def = load_pet(&path).expect("pet.toml du Texel");
    let (_, svg) = drawn(&FLESH);
    let rig = Rig::parse(svg.as_bytes()).expect("le dessin du gabarit");
    def.set_variants(Vec::new()).expect("sans autres dessins");
    def.appearance = Appearance::Rig {
        svg: svg.into_bytes().into(),
        height: (rig.bounds.height() * 0.5) as f32,
    };
    let def = Arc::new(def);
    let art = PetArt::load(&def).expect("le dessin du gabarit, chargé");
    assert!(
        art.width > 0.0 && (38.0..41.0).contains(&art.height),
        "{}",
        art.height
    );
    let baked = art.baked.clone().expect("il se cuit en images");
    assert!(
        !baked.is_empty() && baked.len() <= 32,
        "{} morceaux",
        baked.len()
    );

    let world = World::new(vec![Screen {
        frame: Rect::new(0.0, 0.0, 1280.0, 800.0),
        usable: Rect::new(0.0, 25.0, 1280.0, 700.0),
        scale: 2.0,
    }]);
    let mut pet = Pet::spawn(0, Arc::clone(&def), 11, &world, Some(600.0));
    let input = Input {
        cursor: Some(Vec2::new(640.0, 600.0)),
        local_hour: 15.0,
        ..Input::default()
    };
    let canvas = art.canvas();
    for step in 0..(30.0 / TICK) as usize {
        pet.step(TICK, &world, &input);
        // Une image par seconde : elle se dessine, et n'est pas vide.
        if step % (1.0 / TICK) as usize != 0 {
            continue;
        }
        let view = pet.view(0.5);
        let mut list = DisplayList::new((canvas.width * 2.0) as u32, (canvas.height * 2.0) as u32);
        paint_pet(
            &art,
            &view,
            &Frame {
                origin: view.ground - canvas.anchor,
                scale: 2.0,
            },
            &Style::default(),
            &mut list,
        );
        let drawn = list
            .commands
            .iter()
            .filter(|c| matches!(c, Command::Fill { .. } | Command::Image { .. }))
            .count();
        assert!(drawn > 0, "rien de dessiné à l'image {step}");
    }
}
