//! Le gabarit : ce que le moteur sait du corps d'une espèce.
//!
//! Un animal fait d'après un gabarit ne décrit plus son corps trait par
//! trait : sa race donne ses mesures, et le gabarit de son espèce apporte le
//! reste. Ce module porte ce qui ne dépend pas de la race :
//!
//! - [`Spine`] : la colonne, une articulation par articulation réelle, avec
//!   ce que chacune peut plier. Le moteur demande une courbure par région
//!   ([`Bend`]) et chaque articulation en prend sa part, comme sur l'animal ;
//! - [`Hinge`] et [`LongBones`] : les pattes, leurs os et jusqu'où plie
//!   chaque articulation ;
//! - [`SegmentMass`] : ce que pèse chaque partie du corps et où est son
//!   centre de gravité, pour l'équilibre ;
//! - [`Stance`] : le squelette debout d'un animal, posé d'après les mesures
//!   de sa race ([`Measures`]) et le bâti de son espèce ([`Build`]) ;
//! - [`sheep`] : les chiffres du mouton.
//!
//! Rien ici n'est propre au mouton : une espèce au dos plus souple a
//! d'autres chiffres dans la même colonne.
//!
//! **D'où viennent les chiffres.** Chacun dit son origine ([`Origin`]) et
//! cite son article, à l'endroit où il est écrit. Les angles sont en degrés
//! et les longueurs dans l'unité de l'article, pour qu'on puisse les
//! comparer à leur source d'un coup d'œil ; les essais refont les sommes que
//! les articles publient.
//!
//! **Ce que ça coûte.** Ce que chaque région peut plier est compté une
//! fois, à la compilation ; plier la colonne demande ensuite une division
//! et une multiplication par articulation, une trentaine chez le mouton.
//! Rien n'est alloué, rien n'est calculé tant que le moteur ne le demande
//! pas. L'essai de charge `spine` le mesure pour mille animaux.
//!
//! **Le repère** est celui des dessins : l'animal est de profil, la tête
//! vers les x croissants, et y descend.

mod body;
mod drawing;
mod limb;
mod locks;
mod mass;
mod mat;
mod shading;
pub mod sheep;
mod spine;
mod stance;
mod strands;

pub use body::{
    Body, Ear, Fleece, Flesh, HeadWool, Horn, OpenMouth, Regions, Skull, Udder, WoolGrowth, bounds,
    cut, inflate, smooth, swing, tube,
};
pub use drawing::{Coat, drawing};
pub use limb::{Digits, Hinge, LongBones};
pub use mass::{Segment, SegmentMass, WARMBLOOD, WARMBLOOD_BODY, center_of_mass, total_mass};
pub use spine::{Bend, Joint, Range, Region, Spine};
pub use stance::{Build, ForeLimb, HindLimb, Measures, Stance, angle_at};

/// D'où vient un chiffre du gabarit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Origin {
    /// Mesuré sur l'espèce, et relu dans le texte de l'article.
    Measured,
    /// Mesuré sur l'espèce, d'après le résumé de l'article.
    Summary,
    /// Calculé d'après une loi publiée pour des espèces voisines.
    Derived,
    /// Mesuré sur une autre espèce, faute de mesure sur celle-ci : à
    /// remplacer dès qu'une mesure existe.
    Borrowed,
}
