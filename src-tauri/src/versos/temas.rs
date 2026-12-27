//! De qué habla cada canción.
//!
//! Cada tema se describe con unas pocas frases en español, inglés y portugués,
//! redactadas para el producto. La nota de una canción en un tema es el parecido
//! medio de sus tres estrofas más cercanas a esas frases. Como hay temas que se
//! parecen a casi todo (el amor) y otros a casi nada (la protesta), cada nota se
//! compara con la de una canción corriente en **ese** tema, no con las de otros.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::modelo::{normalizar, Modelo, DIMENSION};
use crate::error::NsResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Tema {
    Amor,
    Desamor,
    Deseo,
    Fiesta,
    Superacion,
    Nostalgia,
    Soledad,
    Amistad,
    Familia,
    Fe,
    Protesta,
    Viaje,
    Calle,
    Duelo,
}

impl Tema {
    pub const TODOS: [Self; 14] = [
        Self::Amor,
        Self::Desamor,
        Self::Deseo,
        Self::Fiesta,
        Self::Superacion,
        Self::Nostalgia,
        Self::Soledad,
        Self::Amistad,
        Self::Familia,
        Self::Fe,
        Self::Protesta,
        Self::Viaje,
        Self::Calle,
        Self::Duelo,
    ];

    fn frases(self) -> [&'static str; 6] {
        match self {
            Self::Amor => [
                "Te amo y quiero pasar toda mi vida contigo",
                "Estoy enamorado de ti, eres todo para mí",
                "I love you and I want to be with you forever",
                "You are the love of my life",
                "Eu te amo e quero ficar com você para sempre",
                "Você é o amor da minha vida",
            ],
            Self::Desamor => [
                "Me dejaste y me rompiste el corazón",
                "Ya no me quieres, lo nuestro se terminó",
                "You left me and you broke my heart",
                "It is over between us, you don't love me anymore",
                "Você me deixou e partiu meu coração",
                "Nosso amor acabou, você não me quer mais",
            ],
            Self::Deseo => [
                "Quiero besar tu cuerpo y hacerte el amor esta noche",
                "Tu piel me provoca, quítate la ropa",
                "I want your body tonight, touch me",
                "Take off your clothes and come to my bed",
                "Quero beijar seu corpo a noite inteira",
                "Sua pele me provoca, vem para a minha cama",
            ],
            Self::Fiesta => [
                "Vamos a bailar y a beber toda la noche en la fiesta",
                "Sube el volumen, manos arriba, que siga la rumba",
                "Let's party and dance all night long in the club",
                "Turn up the music and put your hands up",
                "Vamos dançar e beber a noite toda na festa",
                "Aumenta o som, mãos para cima, hoje é festa",
            ],
            Self::Superacion => [
                "Me levanto después de cada caída y nunca me rindo",
                "Soy más fuerte, voy a cumplir mis sueños",
                "I get back up every time I fall and I never give up",
                "I am stronger now and I will make my dreams come true",
                "Eu me levanto depois de cada queda e nunca desisto",
                "Sou mais forte, vou realizar meus sonhos",
            ],
            Self::Nostalgia => [
                "Recuerdo aquellos tiempos que ya no volverán",
                "Cómo extraño los días de mi juventud",
                "I remember the good old days that will never come back",
                "I miss the days when we were young",
                "Lembro daqueles tempos que não voltam mais",
                "Que saudade dos dias da minha juventude",
            ],
            Self::Soledad => [
                "Estoy solo en mi cuarto y nadie me escucha",
                "Me siento vacío y perdido en esta soledad",
                "I am all alone and nobody hears me",
                "I feel empty and lost in my loneliness",
                "Estou sozinho no meu quarto e ninguém me ouve",
                "Me sinto vazio e perdido nesta solidão",
            ],
            Self::Amistad => [
                "Amigo mío, siempre puedes contar conmigo",
                "Mis amigos están conmigo en las buenas y en las malas",
                "You've got a friend, you can always count on me",
                "My friends stand by me through good and bad times",
                "Meu amigo, você sempre pode contar comigo",
                "Meus amigos estão comigo nos bons e maus momentos",
            ],
            Self::Familia => [
                "Mamá, gracias por todo lo que me diste",
                "Mi padre me enseñó a vivir y mis hijos son mi vida",
                "Mother, thank you for everything you gave me",
                "My father taught me how to live, my children are my life",
                "Mãe, obrigado por tudo o que você me deu",
                "Meu pai me ensinou a viver e meus filhos são minha vida",
            ],
            Self::Fe => [
                "Señor, mi Dios, a ti te alabo y en ti confío",
                "Jesús me salvó, gloria a Dios en el cielo",
                "Lord, my God, I praise you and I trust in you",
                "Jesus saved me, glory to God in heaven",
                "Senhor, meu Deus, eu te louvo e confio em ti",
                "Jesus me salvou, glória a Deus no céu",
            ],
            Self::Protesta => [
                "El pueblo lucha contra la injusticia y el gobierno corrupto",
                "No queremos más guerra, queremos libertad",
                "The people fight against injustice and corrupt government",
                "No more war, we want freedom and justice",
                "O povo luta contra a injustiça e o governo corrupto",
                "Não queremos mais guerra, queremos liberdade",
            ],
            Self::Viaje => [
                "Me voy por la carretera sin mirar atrás",
                "Hago mis maletas para recorrer el mundo",
                "I am driving down the highway, leaving town",
                "I pack my bags to travel around the world",
                "Vou pela estrada sem olhar para trás",
                "Faço as malas para conhecer o mundo",
            ],
            Self::Calle => [
                "Crecí en el barrio, en la calle, haciendo dinero",
                "Tengo carros caros, cadenas de oro y enemigos",
                "I grew up in the hood, hustling to get money",
                "I got expensive cars, gold chains and enemies",
                "Cresci na quebrada, na rua, fazendo dinheiro",
                "Tenho carro caro, corrente de ouro e inimigos",
            ],
            Self::Duelo => [
                "Te fuiste al cielo y no pude despedirme de ti",
                "La muerte se llevó a quien yo más quería",
                "You passed away and I never got to say goodbye",
                "Death took the one I loved the most",
                "Você foi para o céu e não pude me despedir",
                "A morte levou quem eu mais amava",
            ],
        }
    }
}

impl Tema {
    /// Los que casi cualquier canción roza sin tratar de ellos: un «gracias a
    /// Dios» no hace una canción de fe.
    fn dudoso(self) -> bool {
        matches!(
            self,
            Self::Amistad
                | Self::Familia
                | Self::Fe
                | Self::Protesta
                | Self::Viaje
                | Self::Duelo
                | Self::Superacion
        )
    }
}

/// Las frases de los temas, ya en vectores.
pub struct Temario {
    vectores: Vec<(Tema, Vec<Vec<f32>>)>,
}

impl Temario {
    /// # Errors
    ///
    /// [`crate::error::NsError::Internal`] si la inferencia falla.
    pub fn nuevo(modelo: &mut Modelo) -> NsResult<Self> {
        let mut vectores = Vec::with_capacity(Tema::TODOS.len());
        for t in Tema::TODOS {
            let v = modelo.vectores(&t.frases())?;
            // Una frase media por idioma: cada letra se compara con las de todos,
            // pero manda la más cercana, que suele ser la de su lengua.
            let medias = v
                .chunks(2)
                .map(|par| {
                    let mut m = vec![0f32; DIMENSION];
                    for x in par {
                        for (a, b) in m.iter_mut().zip(x) {
                            *a += b;
                        }
                    }
                    normalizar(&mut m);
                    m
                })
                .collect();
            vectores.push((t, medias));
        }
        Ok(Self { vectores })
    }

    /// La nota de una canción (sus estrofas comprimidas) en cada tema, en el
    /// orden de [`Tema::TODOS`].
    #[must_use]
    pub fn notas(&self, estrofas: &[i8]) -> [f32; 14] {
        let mut salida = [0f32; 14];
        for (nota, (_, idiomas)) in salida.iter_mut().zip(&self.vectores) {
            let mut mejores: Vec<f32> = estrofas
                .as_chunks::<DIMENSION>()
                .0
                .iter()
                .map(|e| {
                    idiomas
                        .iter()
                        .map(|v| super::indice::parecido(v, e))
                        .fold(f32::NEG_INFINITY, f32::max)
                })
                .collect();
            mejores.sort_by(|a, b| b.total_cmp(a));
            mejores.truncate(3);
            if !mejores.is_empty() {
                *nota = mejores.iter().sum::<f32>() / mejores.len() as f32;
            }
        }
        salida
    }
}

/// Lo que hace falta para que una canción sea de un tema: cuánto destaca su
/// significado (en desviaciones típicas) más lo que aporta que lo nombre.
const EXIGE: f32 = 2.3;
/// Lo mismo para los temas que se nombran de paso en canciones de otra cosa.
const EXIGE_DUDOSO: f32 = 2.9;
/// Lo que suma cada verso que nombra el tema, y cuántos cuentan.
const POR_VERSO: f32 = 0.5;
const MAX_NOMBRA: u8 = 4;
/// Aunque lo nombre mucho, si su significado no destaca ni esto no habla de eso.
const MINIMO: f32 = 0.3;
/// Temas de una canción como mucho.
const MAX_TEMAS: usize = 3;

/// Palabras que nombran cada tema en español, inglés y portugués, en el orden de
/// [`Tema::TODOS`]: sin tildes, `*` para lo que empieza así y `_` en las de dos
/// palabras. Redactadas para el producto.
const PALABRAS: [&str; 14] = [
    "amo te_amo te_quiero amor* enamorad* love* loving amando paixao apaixonad* querer*",
    "olvid* dejaste dejo adios ruptura engan* mentir* traicion* sin_ti ex broke broken left cheat* goodbye without_you over_you esquec* deixou sem_voce traica* mentira*",
    "cuerpo* cama bes* piel labios desnud* sexy body bed kiss* touch* skin lips naked beij* corpo pele",
    "fiesta* bail* rumba* perre* discoteca disco tragos copas party dance* dancing dj club festa* danc* balada",
    "sueno* fuerte* levant* venc* luch* lograr* rend* triunf* campeon* stronger strong dream* rise survive* believe champion* never_give fight* sonho* forca desist* conquist*",
    "recuerd* extran* memoria* ayer aquellos nostalgia ninez juventud remember* memor* miss yesterday used_to nostalg* lembr* saudade* ontem",
    "solo sola soledad vacio nadie alone lonely loneliness empty nobody sozinh* solidao vazio ninguem",
    "amigo* amiga* friend* amistad* hermanos compadre* parcero* brothers amizade parceiro* camarada*",
    "madre* mi_mama mi_papa mi_viejo mi_vieja mis_viejos padre* mi_hijo mi_hija hijos abuel* familia mi_hermano mi_hermana mother* mama_said my_mom father* my_dad my_son daughter* family grandma mae meu_pai filh* avo",
    "dios jesus* cristo oracion* rezo rezar rezando bendi* alaba* aleluya god lord pray* praying bless* hallelujah holy deus louv* fe",
    "guerra* mi_pueblo el_pueblo libertad gobierno* justicia injusticia* patria revolucion* corrup* politic* soldado* war freedom government justice injustice* revolution soldier* racis* povo liberdade governo justica",
    "viaj* carretera* maleta* avion rumbo_a kilometro* road* highway travel* driving miles train plane suitcase* leaving_town estrada* viag* malas",
    "calle* barrio* dinero billete* cadena* lambo* plata gang* pistola* street* hood money cash chain* hustl* rich guns quebrada dinheiro favela",
    "muerte murio moriste murieron tumba descansa* luto falleci* funeral* desde_el_cielo al_cielo dead died death to_heaven in_heaven grave rest_in bury buried morte morreu",
];

/// Cuántos versos distintos de una letra nombran cada tema.
#[must_use]
pub fn nombra(versos: &[super::indice::Verso]) -> [u8; 14] {
    use crate::inteligencia_lirica::texto::normalizar as normal;
    let mut cuenta = [0u8; 14];
    let mut vistos = std::collections::HashSet::new();
    for v in versos {
        let palabras: Vec<String> = v
            .texto
            .split(|c: char| !c.is_alphanumeric())
            .map(|p| normal(p).replace('ñ', "n").replace('ç', "c"))
            .filter(|p| !p.is_empty())
            .collect();
        if !vistos.insert(palabras.join(" ")) {
            continue;
        }
        for (n, lista) in cuenta.iter_mut().zip(PALABRAS) {
            let si = lista.split(' ').any(|clave| {
                if let Some(raiz) = clave.strip_suffix('*') {
                    palabras.iter().any(|p| p.starts_with(raiz))
                } else if clave.contains('_') {
                    let juntas: Vec<&str> = clave.split('_').collect();
                    palabras
                        .windows(juntas.len())
                        .any(|w| w.iter().zip(&juntas).all(|(a, b)| a == b))
                } else {
                    palabras.iter().any(|p| p == clave)
                }
            });
            *n = n.saturating_add(u8::from(si));
        }
    }
    cuenta
}

/// Los temas de una canción, el más claro primero. Cuenta lo que significa y lo
/// que nombra: por separado, el significado confunde el duelo con el desamor y
/// las palabras confunden "el cielo de tu boca" con la fe.
#[must_use]
pub fn elegir(notas: &[f32; 14], nombra: &[u8; 14]) -> Vec<(Tema, f32)> {
    let mut r: Vec<(Tema, f32)> = Tema::TODOS
        .into_iter()
        .zip(notas.iter().zip(&CORRIENTE).zip(nombra))
        .map(|(t, ((n, (media, desviacion)), dice))| {
            let dice = f32::from((*dice).min(MAX_NOMBRA)) * POR_VERSO;
            (t, (n - media) / desviacion, dice)
        })
        .filter(|(t, z, dice)| {
            let exige = if t.dudoso() { EXIGE_DUDOSO } else { EXIGE };
            // Los dudosos tienen que nombrarse más de una vez o destacar mucho.
            let probado = !t.dudoso() || *dice > POR_VERSO || *z >= EXIGE_DUDOSO;
            *z >= MINIMO && z + dice >= exige && probado
        })
        .map(|(t, z, dice)| (t, z + dice))
        .collect();
    r.sort_by(|a, b| b.1.total_cmp(&a.1));
    r.truncate(MAX_TEMAS);
    r
}

/// La media y la desviación típica de la nota de cada tema, medidas sobre una
/// biblioteca amplia en varios idiomas. Fijas a propósito: el tema de una canción
/// no depende de qué más hay en la biblioteca.
const CORRIENTE: [(f32, f32); 14] = [
    (0.527, 0.117),
    (0.594, 0.100),
    (0.550, 0.094),
    (0.466, 0.094),
    (0.488, 0.073),
    (0.368, 0.077),
    (0.382, 0.087),
    (0.495, 0.086),
    (0.419, 0.080),
    (0.469, 0.095),
    (0.223, 0.067),
    (0.450, 0.079),
    (0.354, 0.083),
    (0.518, 0.094),
];

/// Quita de una petición lo que no dice de qué habla ("canciones que hablen
/// de…"): esas palabras se parecen a cualquier letra que mencione canciones.
#[must_use]
pub fn sin_rodeos(texto: &str) -> String {
    const RODEOS: [&str; 24] = [
        "canciones que hablen de",
        "canciones que hablan de",
        "canciones que digan",
        "canciones sobre",
        "canciones de",
        "canción que habla de",
        "canción sobre",
        "letras que hablen de",
        "letras sobre",
        "algo sobre",
        "que hable de",
        "que hablen de",
        "songs that talk about",
        "songs about",
        "song about",
        "lyrics about",
        "something about",
        "músicas que falam de",
        "músicas que falem de",
        "músicas sobre",
        "canções que falam de",
        "canções sobre",
        "letras que falam de",
        "algo que fale de",
    ];
    let limpio = texto.trim();
    let bajo = limpio.to_lowercase();
    for r in RODEOS {
        if let Some(resto) = bajo.strip_prefix(r) {
            let resto = resto.trim();
            if !resto.is_empty() {
                return resto.to_owned();
            }
        }
    }
    limpio.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn una_peticion_se_queda_en_lo_que_importa() {
        assert_eq!(
            sin_rodeos("Canciones que hablen de despedidas"),
            "despedidas"
        );
        assert_eq!(sin_rodeos("songs about the sea"), "the sea");
        assert_eq!(sin_rodeos("canciones de"), "canciones de");
        assert_eq!(sin_rodeos(" el mar "), "el mar");
    }

    #[test]
    fn una_cancion_corriente_no_tiene_tema_y_una_clara_tiene_los_suyos_en_orden() {
        let media = CORRIENTE.map(|c| c.0);
        assert!(elegir(&media, &[4; 14]).is_empty(), "nombrarlo no basta");
        let mut n = media;
        for (i, z) in [(0, 2.4), (3, 4.0), (5, 3.0), (7, 1.5)] {
            n[i] += CORRIENTE[i].1 * z;
        }
        let r: Vec<Tema> = elegir(&n, &[0; 14]).into_iter().map(|x| x.0).collect();
        assert_eq!(r, [Tema::Fiesta, Tema::Nostalgia, Tema::Amor]);
        let mut dice = [0; 14];
        dice[7] = 2;
        assert!(elegir(&n, &dice).iter().any(|x| x.0 == Tema::Nostalgia));
        n[0] = media[0];
        // Un tema dudoso no entra por nombrarlo de paso; nombrado de veras, sí.
        assert!(elegir(&n, &dice).iter().all(|x| x.0 != Tema::Amistad));
        dice[7] = 3;
        assert!(elegir(&n, &dice).iter().any(|x| x.0 == Tema::Amistad));
    }

    #[test]
    fn un_verso_repetido_nombra_su_tema_una_vez() {
        let v = |t: &str| super::super::indice::Verso {
            texto: t.into(),
            inicio_ms: None,
            traduccion: None,
        };
        let n = nombra(&[
            v("Mi mamá, te quiero"),
            v("mi mama te quiero"),
            v("Ven, mama, dale"),
            v("Señor, Dios mío"),
        ]);
        assert_eq!((n[0], n[8], n[9]), (1, 1, 1));
        assert_eq!(n[10], 0);
    }
}
