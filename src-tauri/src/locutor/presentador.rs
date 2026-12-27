//! Lo que dice quien presenta un concierto (ADR-027).
//!
//! Cada intervención se compone de piezas: un saludo, algo sobre la noche y la entrada
//! del artista. Las piezas se barajan por concierto y no se repite ninguna hasta que se
//! han dicho todas, así que dos noches seguidas no suenan igual. Solo cuenta lo que se
//! sabe: quién toca, cuántas canciones y cuál viene.

use super::guiones::Linea;
use crate::catalogo::texto::sin_artista;
use crate::concierto::caracter::Caracter;
use crate::concierto::cartel::{Cartel, PapelCancion};
use crate::radio::reloj::splitmix64;

/// Cuándo habla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Momento {
    /// Sale un artista: su posición en el cartel.
    Acto(usize),
    /// Antes de una canción: su posición en el concierto entero.
    Cancion(usize),
    Final,
}

/// Una de cada cuántas canciones, más o menos, se presenta.
const CADA: u64 = 3;

struct Textos {
    saludo: &'static [&'static str],
    /// La noche de un solo artista.
    ambiente: &'static [&'static str],
    /// Un festival: `{n}` artistas.
    festival: &'static [&'static str],
    /// Entre dos artistas: `{antes}` acaba de tocar.
    puente: &'static [&'static str],
    /// Quien cierra un festival.
    cabeza: &'static [&'static str],
    entrada: &'static [&'static str],
    /// `{cuantas}` canciones, si son bastantes para contarlo.
    cuenta: &'static [&'static str],
    cancion: &'static [&'static str],
    balada: &'static [&'static str],
    cierre: &'static [&'static str],
    bis: &'static [&'static str],
    /// Antes de una canción de las que se escuchan en silencio.
    silencio: &'static [&'static str],
    gracias: &'static [&'static str],
    despedida: &'static [&'static str],
}

const ES: Textos = Textos {
    saludo: &[
        "¡Buenas noches!",
        "¡Hola a todo el mundo!",
        "¡Qué ganas teníamos de esto!",
        "¡Bienvenidos!",
        "¡Por fin llegó la hora!",
        "¡Pero qué gentío!",
        "¡Hola, hola! ¿Se me oye bien?",
        "¡Buenas noches a los de adelante y a los de atrás!",
        "¡Ya estamos aquí!",
        "¡Esto se llenó!",
        "¡Qué noche tan buena para un concierto!",
        "¡Arriba esas manos!",
        "¡Gracias por venir!",
        "¿Cómo están? ¡No los oigo!",
    ],
    ambiente: &[
        "Se apagan las luces y se enciende la noche.",
        "Guarden la voz, que la van a necesitar.",
        "Esta noche no se viene a mirar: se viene a cantar.",
        "Los instrumentos están afinados y el público también.",
        "Quien no se sepa la letra, que se la invente.",
        "Busquen a alguien a quien abrazar en el estribillo.",
        "Hay noches que se recuerdan toda la vida, y esta tiene muy buena pinta.",
        "Detrás del telón ya se oyen pasos.",
        "Dejen los problemas en la puerta, que aquí no caben.",
        "Llevamos todo el día probando sonido, y ha valido la pena.",
        "Hoy tocan para ustedes, y solo para ustedes.",
        "Si alguien vino obligado, en tres canciones nos lo agradece.",
        "El escenario está listo, las luces están listas, y ustedes, por lo que oigo, también.",
        "Respiren hondo, que esto empieza fuerte.",
    ],
    festival: &[
        "Esta noche tenemos {n} artistas y ninguna prisa.",
        "Hoy hay festival: {n} artistas en el mismo escenario.",
        "Son {n} artistas, una sola noche y todo el volumen.",
        "Les espera un cartel de {n} artistas, de menos a más.",
        "Busquen buen sitio: hoy pasan por aquí {n} artistas.",
        "Un escenario y {n} artistas. Las cuentas salen.",
        "Hoy no hay que elegir: son {n} artistas y se quedan todos.",
        "Tenemos {n} artistas y mucha noche por delante.",
    ],
    puente: &[
        "Lo de {antes} fue una locura. Y no hemos terminado.",
        "¡Otro aplauso para {antes}! Y ahora, sigan de pie.",
        "Gracias, {antes}. El listón queda muy alto.",
        "Después de {antes}, solo se puede seguir subiendo.",
        "¿Les gustó {antes}? Pues prepárense.",
        "Tomen agua, estiren las piernas y vuelvan a su sitio.",
        "Cambiamos de guitarras, pero no de ganas.",
        "Mientras se mueven los cables, vayan calentando la garganta.",
        "¿Todavía queda energía? Me parece que sí.",
        "La noche sigue, y lo que viene es muy bueno.",
        "Que nadie se vaya, que esto apenas toma vuelo.",
        "Un respiro cortito, y volvemos a la carga.",
    ],
    cabeza: &[
        "Llegó el momento que muchos esperaban.",
        "Hemos guardado lo mejor para el final.",
        "Esto es lo último de la noche, así que denlo todo.",
        "Sé por quién vinieron muchos de ustedes.",
        "Para cerrar el cartel hacía falta un nombre grande.",
        "Queda una actuación, y es de las que no se olvidan.",
        "Si guardaban voz para alguien, era para este momento.",
        "El final de la noche tiene nombre propio.",
    ],
    entrada: &[
        "Con ustedes, ¡{artista}!",
        "En el escenario, ¡{artista}!",
        "Un aplauso enorme para ¡{artista}!",
        "¡Que se oiga hasta en la calle! ¡{artista}!",
        "Reciban como se merece a ¡{artista}!",
        "Aquí y ahora, ¡{artista}!",
        "Ya no los hago esperar más. ¡{artista}!",
        "Griten conmigo: ¡{artista}!",
        "Directo a sus oídos, ¡{artista}!",
        "Quiero oír ese ruido para ¡{artista}!",
        "Y ahora sí. ¡{artista}!",
        "El escenario es de ¡{artista}!",
        "Llega el turno de ¡{artista}!",
        "Tres, dos, uno. ¡{artista}!",
        "Bienvenida con todo a ¡{artista}!",
        "No necesita presentación, pero me encanta decirlo: ¡{artista}!",
    ],
    cuenta: &[
        "Son {cuantas} canciones, ni una de relleno.",
        "Traen {cuantas} canciones bajo el brazo.",
        "Hay {cuantas} canciones en la lista, y ya me sé el final.",
        "Nos esperan {cuantas} canciones. Repartan la energía.",
        "Van a sonar {cuantas} canciones, así que pónganse cómodos.",
    ],
    cancion: &[
        "Y ahora, {titulo}.",
        "La que viene se la saben: {titulo}.",
        "Esta es para cantarla: {titulo}.",
        "No paramos. Sigue {titulo}.",
        "¿Listos para otra? {titulo}.",
        "A ver quién se sabe esta: {titulo}.",
        "Atención, que suena {titulo}.",
        "¡Cómo suena esto en vivo! Vamos con {titulo}.",
        "Seguimos con {titulo}.",
        "Suban las manos para {titulo}.",
        "Los veo con ganas de {titulo}.",
        "Me la pidieron en la puerta: {titulo}.",
        "Agárrense, que llega {titulo}.",
        "Esta me gusta mucho. {titulo}.",
        "¡Qué público! Esto merece {titulo}.",
        "Una más para el recuerdo: {titulo}.",
        "Con esta no se queda nadie quieto. {titulo}.",
        "Más fuerte todavía: {titulo}.",
        "Silencio un segundo. ¿Ya saben cuál es? {titulo}.",
        "Ahora le toca a {titulo}.",
        "Desde aquí se los ve felices. Seguimos: {titulo}.",
        "Si la cantan todos, suena mejor: {titulo}.",
    ],
    balada: &[
        "Bajamos un poco las luces. {titulo}.",
        "Saquen los teléfonos y enciendan la luz. {titulo}.",
        "Esta se escucha con el corazón: {titulo}.",
        "Un momento de calma, con {titulo}.",
        "Abracen a quien tengan al lado. {titulo}.",
        "Ahora, más cerquita. {titulo}.",
        "Para cerrar los ojos: {titulo}.",
        "Que solo se oiga la voz. {titulo}.",
        "Hay canciones que piden silencio. {titulo}.",
        "Respiramos un momento con {titulo}.",
        "Esta va para quien se echa de menos. {titulo}.",
        "Quiero ver un cielo de luces para {titulo}.",
    ],
    cierre: &[
        "Se acerca el final, y lo hace con {titulo}.",
        "Ya queda poco, así que no se guarden nada. {titulo}.",
        "Esta tenía que sonar hoy. {titulo}.",
        "La última antes de despedirse: {titulo}.",
        "Todo lo que les quede, ahora. {titulo}.",
        "Para terminar por todo lo alto: {titulo}.",
        "¿Creían que se nos olvidaba? {titulo}.",
        "El último empujón. {titulo}.",
    ],
    bis: &[
        "¿Quieren otra? ¡Pues hay otra! {titulo}.",
        "No se iban a ir sin esta. {titulo}.",
        "¡Los oyeron! Vuelven con {titulo}.",
        "Una más, y porque la pidieron ustedes: {titulo}.",
        "¡Eso sí es pedir un bis! {titulo}.",
        "De vuelta al escenario, con {titulo}.",
        "Me dicen que queda una. Y qué una. {titulo}.",
        "Ahora sí, la última de verdad: {titulo}.",
        "Tanto gritar tiene premio. {titulo}.",
        "La que todos esperaban: {titulo}.",
    ],
    silencio: &[
        "Para esta les pido silencio. {titulo}.",
        "Cierren los ojos y escuchen. {titulo}.",
        "Esta no se grita: se escucha. {titulo}.",
        "Que no se oiga ni un suspiro. {titulo}.",
        "Bajemos la voz, que viene algo muy especial. {titulo}.",
        "Guarden los aplausos para el final. {titulo}.",
        "Respiren hondo. {titulo}.",
        "Hay canciones que merecen toda la sala en calma. {titulo}.",
    ],
    gracias: &[
        "¡Qué noche!",
        "¡Un aplauso para {artista}!",
        "¡Gracias, {artista}!",
        "Se encienden las luces, y siguen cantando.",
        "Esto fue {artista}, y esto fueron ustedes.",
        "Han sido un público de los que no se olvidan.",
        "Me quedo sin voz y sin palabras.",
        "Si mañana están afónicos, valió la pena.",
        "Hasta aquí llegó la música, por hoy.",
        "¡Así se despide un concierto!",
        "Ustedes hicieron la mitad del concierto.",
        "Otro aplauso, que se lo han ganado.",
    ],
    despedida: &[
        "Gracias a todos, y buen regreso a casa.",
        "Gracias por venir, y ¡buenas noches!",
        "Cuídense mucho, y hasta la próxima.",
        "Nos vemos en el próximo concierto.",
        "Vuelvan a casa cantando.",
        "Recojan sus cosas, pero llévense la música.",
        "Que descansen, si pueden.",
        "Hasta la próxima, que ojalá sea pronto.",
        "Salgan con calma, que la noche es larga.",
        "Buenas noches, y sueñen con música.",
        "Las puertas se cierran, pero esto se repite cuando quieran.",
        "Un abrazo para cada fila. ¡Buenas noches!",
    ],
};

const EN: Textos = Textos {
    saludo: &[
        "Good evening!",
        "Hello, everybody!",
        "We have been waiting for this!",
        "Welcome, welcome!",
        "The time has come at last!",
        "Look at this crowd!",
        "Hello out there! Can you hear me?",
        "Good evening to the front row, and to the very back!",
        "Here we are!",
        "What a full house!",
        "What a night for a show!",
        "Hands up, everyone!",
        "Thank you for coming!",
        "How are you doing? I can't hear you!",
    ],
    ambiente: &[
        "The lights go down, and the night lights up.",
        "Save your voice. You are going to need it.",
        "Nobody came here to watch. We came to sing.",
        "The instruments are in tune, and so are you.",
        "If you don't know the words, make them up.",
        "Find someone to hug in the chorus.",
        "Some nights stay with you forever, and this one looks good.",
        "I can hear footsteps behind the curtain.",
        "Leave your troubles at the door. There is no room for them here.",
        "We have been checking the sound all day, and it was worth it.",
        "Tonight they play for you, and only for you.",
        "If somebody dragged you here, you will thank them in three songs.",
        "The stage is ready, the lights are ready, and so are you, from what I hear.",
        "Take a deep breath. This starts big.",
    ],
    festival: &[
        "Tonight we have {n} artists and no hurry at all.",
        "It is festival night: {n} artists on the same stage.",
        "That is {n} artists, one night, and all the volume.",
        "We have a bill of {n} artists, and it only gets bigger.",
        "Find a good spot. We have {n} artists coming through.",
        "One stage, {n} artists. The numbers work.",
        "No need to choose tonight: {n} artists, and you get them all.",
        "We have {n} artists, and a long night ahead.",
    ],
    puente: &[
        "{antes} was something else. And we are not done.",
        "One more time for {antes}! And stay on your feet.",
        "Thank you, {antes}. The bar is very high now.",
        "After {antes}, the only way is up.",
        "Did you like {antes}? Then get ready.",
        "Drink some water, stretch your legs, and come right back.",
        "New guitars, same energy.",
        "While they move the cables, warm up your voice.",
        "Any energy left? I think so.",
        "The night goes on, and what comes next is very good.",
        "Nobody leave. We are just taking off.",
        "A short breath, and here we go again.",
    ],
    cabeza: &[
        "This is the moment many of you were waiting for.",
        "We saved the best for last.",
        "This is the last act of the night, so give it everything.",
        "I know who many of you came to see.",
        "To close the bill, we needed a big name.",
        "One act to go, and it is one to remember.",
        "If you were saving your voice, this is why.",
        "The end of the night has a name.",
    ],
    entrada: &[
        "Please welcome {artista}!",
        "On stage, {artista}!",
        "A huge round of applause for {artista}!",
        "Let them hear you in the street! {artista}!",
        "Give it up for {artista}!",
        "Right here, right now, {artista}!",
        "I won't keep you waiting. {artista}!",
        "Say it with me: {artista}!",
        "Straight to your ears, {artista}!",
        "Make some noise for {artista}!",
        "And now, yes. {artista}!",
        "The stage belongs to {artista}!",
        "It is time for {artista}!",
        "Three, two, one. {artista}!",
        "A big welcome to {artista}!",
        "No introduction needed, but I love saying it: {artista}!",
    ],
    cuenta: &[
        "There are {cuantas} songs tonight, and no filler.",
        "We have {cuantas} songs coming.",
        "There are {cuantas} songs on the list, and I know how it ends.",
        "We have {cuantas} songs ahead. Pace yourselves.",
        "You will hear {cuantas} songs, so get comfortable.",
    ],
    cancion: &[
        "And now, {titulo}.",
        "You know the next one: {titulo}.",
        "This one is for singing: {titulo}.",
        "We don't stop. Next, {titulo}.",
        "Ready for another? {titulo}.",
        "Let's see who knows this one: {titulo}.",
        "Listen up, this is {titulo}.",
        "This sounds so good live! Here is {titulo}.",
        "We go on with {titulo}.",
        "Hands up for {titulo}.",
        "I can see you want {titulo}.",
        "Someone asked for this at the door: {titulo}.",
        "Hold on tight, here comes {titulo}.",
        "I love this one. {titulo}.",
        "What a crowd! You deserve {titulo}.",
        "One more to remember: {titulo}.",
        "Nobody stands still for this one. {titulo}.",
        "Even louder now: {titulo}.",
        "Quiet for a second. Do you know which one? {titulo}.",
        "Now it is time for {titulo}.",
        "You look happy from up here. Next: {titulo}.",
        "It sounds better if we all sing: {titulo}.",
    ],
    balada: &[
        "Let's bring the lights down. {titulo}.",
        "Take out your phones, and turn on the light. {titulo}.",
        "Listen to this one with your heart: {titulo}.",
        "A quiet moment, with {titulo}.",
        "Hug the person next to you. {titulo}.",
        "Now, a little closer. {titulo}.",
        "Close your eyes for this one: {titulo}.",
        "Let's hear only the voice. {titulo}.",
        "Some songs ask for silence. {titulo}.",
        "Let's breathe for a moment with {titulo}.",
        "This one is for someone you miss. {titulo}.",
        "I want to see a sky full of lights for {titulo}.",
    ],
    cierre: &[
        "The end is near, and it comes with {titulo}.",
        "Not long now, so don't hold back. {titulo}.",
        "This one had to be here tonight. {titulo}.",
        "The last one before goodbye: {titulo}.",
        "Everything you have left, now. {titulo}.",
        "Let's finish in style: {titulo}.",
        "Did you think we forgot? {titulo}.",
        "One last push. {titulo}.",
    ],
    bis: &[
        "Do you want more? There is more! {titulo}.",
        "You were not leaving without this one. {titulo}.",
        "They heard you! They are back with {titulo}.",
        "One more, because you asked for it: {titulo}.",
        "Now that is how you ask for an encore! {titulo}.",
        "Back on stage, with {titulo}.",
        "They tell me there is one left. And what a one. {titulo}.",
        "This is really the last one: {titulo}.",
        "All that shouting has a prize. {titulo}.",
        "The one you were all waiting for: {titulo}.",
    ],
    silencio: &[
        "For this one, I ask you for silence. {titulo}.",
        "Close your eyes and listen. {titulo}.",
        "This one is not for shouting. It is for listening. {titulo}.",
        "Let us not hear even a whisper. {titulo}.",
        "Voices down, something very special is coming. {titulo}.",
        "Save your applause for the end. {titulo}.",
        "Take a deep breath. {titulo}.",
        "Some songs deserve a quiet room. {titulo}.",
    ],
    gracias: &[
        "What a night!",
        "Give it up for {artista}!",
        "Thank you, {artista}!",
        "The lights are on, and you are still singing.",
        "That was {artista}, and that was you.",
        "You have been a crowd to remember.",
        "I have no voice left, and no words.",
        "If you lose your voice tomorrow, it was worth it.",
        "That is all the music for today.",
        "Now that is how you end a show!",
        "You were half of this concert.",
        "One more round of applause. They earned it.",
    ],
    despedida: &[
        "Thank you all, and get home safe.",
        "Thank you for coming, and good night!",
        "Take care, and until next time.",
        "See you at the next show.",
        "Go home singing.",
        "Take your things, and take the music with you.",
        "Sleep well, if you can.",
        "Until next time. Let's make it soon.",
        "Take your time on the way out. The night is long.",
        "Good night, and dream of music.",
        "The doors are closing, but we can do this again whenever you like.",
        "A hug for every row. Good night!",
    ],
};

const PT: Textos = Textos {
    saludo: &[
        "Boa noite!",
        "Olá, todo mundo!",
        "Que vontade de estar aqui!",
        "Sejam bem-vindos!",
        "Chegou a hora, até que enfim!",
        "Mas quanta gente!",
        "Olá, olá! Dá para me ouvir?",
        "Boa noite para quem está na frente e para quem está lá atrás!",
        "Aqui estamos!",
        "A casa está cheia!",
        "Que noite boa para um show!",
        "Mãos para cima!",
        "Obrigado por vir!",
        "Como vocês estão? Não ouvi!",
    ],
    ambiente: &[
        "As luzes se apagam e a noite se acende.",
        "Guardem a voz, que vocês vão precisar.",
        "Hoje ninguém veio olhar: viemos cantar.",
        "Os instrumentos estão afinados, e o público também.",
        "Quem não souber a letra, que invente.",
        "Procurem alguém para abraçar no refrão.",
        "Há noites que ficam para sempre, e esta promete.",
        "Atrás da cortina já se ouvem passos.",
        "Deixem os problemas na porta, que aqui não cabem.",
        "Passamos o dia testando o som, e valeu a pena.",
        "Hoje tocam para vocês, e só para vocês.",
        "Se alguém veio obrigado, em três músicas vai agradecer.",
        "O palco está pronto, as luzes estão prontas, e vocês, pelo que ouço, também.",
        "Respirem fundo, que começa forte.",
    ],
    festival: &[
        "Esta noite temos {n} artistas e nenhuma pressa.",
        "Hoje tem festival: {n} artistas no mesmo palco.",
        "São {n} artistas, uma noite só e todo o volume.",
        "Temos um cartaz de {n} artistas, e só vai crescendo.",
        "Procurem um bom lugar: hoje passam por aqui {n} artistas.",
        "Um palco e {n} artistas. A conta fecha.",
        "Hoje não é preciso escolher: são {n} artistas e ficam todos.",
        "Temos {n} artistas e muita noite pela frente.",
    ],
    puente: &[
        "{antes} foi uma loucura. E ainda não acabou.",
        "Mais um aplauso para {antes}! E continuem de pé.",
        "Obrigado, {antes}. Ficou difícil superar.",
        "Depois de {antes}, só dá para subir.",
        "Gostaram de {antes}? Então se preparem.",
        "Bebam água, estiquem as pernas e voltem ao lugar.",
        "Mudam as guitarras, mas não a vontade.",
        "Enquanto arrumam os cabos, vão aquecendo a voz.",
        "Ainda tem energia? Acho que sim.",
        "A noite continua, e o que vem é muito bom.",
        "Ninguém vai embora, que está só começando.",
        "Uma pausa curtinha, e já voltamos com tudo.",
    ],
    cabeza: &[
        "Chegou o momento que muitos esperavam.",
        "Guardamos o melhor para o final.",
        "Este é o último show da noite, então deem tudo.",
        "Eu sei quem muitos de vocês vieram ver.",
        "Para fechar o cartaz, precisávamos de um nome grande.",
        "Falta uma apresentação, e é daquelas que não se esquecem.",
        "Se guardavam a voz para alguém, era para agora.",
        "O final da noite tem nome próprio.",
    ],
    entrada: &[
        "Com vocês, {artista}!",
        "No palco, {artista}!",
        "Um aplauso enorme para {artista}!",
        "Que se ouça até na rua! {artista}!",
        "Recebam como merece {artista}!",
        "Aqui e agora, {artista}!",
        "Não faço vocês esperarem mais. {artista}!",
        "Gritem comigo: {artista}!",
        "Direto para os seus ouvidos, {artista}!",
        "Quero ouvir esse barulho para {artista}!",
        "E agora sim. {artista}!",
        "O palco é de {artista}!",
        "Chegou a vez de {artista}!",
        "Três, dois, um. {artista}!",
        "Boas-vindas com tudo para {artista}!",
        "Não precisa de apresentação, mas adoro dizer: {artista}!",
    ],
    cuenta: &[
        "São {cuantas} músicas, e nenhuma para encher.",
        "Vêm aí {cuantas} músicas.",
        "Há {cuantas} músicas na lista, e eu já sei o final.",
        "Temos {cuantas} músicas pela frente. Dividam a energia.",
        "Vão tocar {cuantas} músicas, então fiquem à vontade.",
    ],
    cancion: &[
        "E agora, {titulo}.",
        "A próxima vocês conhecem: {titulo}.",
        "Esta é para cantar: {titulo}.",
        "Não paramos. Agora, {titulo}.",
        "Prontos para mais uma? {titulo}.",
        "Vamos ver quem sabe esta: {titulo}.",
        "Atenção, que vem {titulo}.",
        "Como isto soa bem ao vivo! Vamos com {titulo}.",
        "Seguimos com {titulo}.",
        "Mãos para cima para {titulo}.",
        "Vejo que vocês querem {titulo}.",
        "Pediram esta na porta: {titulo}.",
        "Segurem firme, que chega {titulo}.",
        "Gosto muito desta. {titulo}.",
        "Que público! Vocês merecem {titulo}.",
        "Mais uma para lembrar: {titulo}.",
        "Com esta ninguém fica parado. {titulo}.",
        "Ainda mais forte: {titulo}.",
        "Silêncio um segundo. Já sabem qual é? {titulo}.",
        "Agora é a vez de {titulo}.",
        "Daqui de cima vocês parecem felizes. Seguimos: {titulo}.",
        "Se todos cantarem, fica melhor: {titulo}.",
    ],
    balada: &[
        "Vamos baixar as luzes. {titulo}.",
        "Peguem os telefones e acendam a luz. {titulo}.",
        "Esta se ouve com o coração: {titulo}.",
        "Um momento de calma, com {titulo}.",
        "Abracem quem está ao lado. {titulo}.",
        "Agora, mais pertinho. {titulo}.",
        "Para fechar os olhos: {titulo}.",
        "Que se ouça só a voz. {titulo}.",
        "Há canções que pedem silêncio. {titulo}.",
        "Respiramos um pouco com {titulo}.",
        "Esta vai para quem faz falta. {titulo}.",
        "Quero ver um céu de luzes para {titulo}.",
    ],
    cierre: &[
        "O final se aproxima, e vem com {titulo}.",
        "Falta pouco, então não guardem nada. {titulo}.",
        "Esta tinha que tocar hoje. {titulo}.",
        "A última antes da despedida: {titulo}.",
        "Tudo o que sobrou, agora. {titulo}.",
        "Para terminar em grande estilo: {titulo}.",
        "Pensaram que a gente ia esquecer? {titulo}.",
        "O último esforço. {titulo}.",
    ],
    bis: &[
        "Querem mais uma? Pois tem mais uma! {titulo}.",
        "Vocês não iam embora sem esta. {titulo}.",
        "Ouviram vocês! Voltam com {titulo}.",
        "Mais uma, porque vocês pediram: {titulo}.",
        "Isso sim é pedir bis! {titulo}.",
        "De volta ao palco, com {titulo}.",
        "Me dizem que falta uma. E que uma. {titulo}.",
        "Agora sim, a última de verdade: {titulo}.",
        "Tanto grito tem prêmio. {titulo}.",
        "A que todos esperavam: {titulo}.",
    ],
    silencio: &[
        "Para esta, eu peço silêncio. {titulo}.",
        "Fechem os olhos e escutem. {titulo}.",
        "Esta não se grita: se escuta. {titulo}.",
        "Que não se ouça nem um suspiro. {titulo}.",
        "Vamos baixar a voz, que vem algo muito especial. {titulo}.",
        "Guardem os aplausos para o final. {titulo}.",
        "Respirem fundo. {titulo}.",
        "Há músicas que merecem a sala inteira em calma. {titulo}.",
    ],
    gracias: &[
        "Que noite!",
        "Um aplauso para {artista}!",
        "Obrigado, {artista}!",
        "As luzes se acendem, e vocês continuam cantando.",
        "Isto foi {artista}, e isto foram vocês.",
        "Vocês foram um público inesquecível.",
        "Fico sem voz e sem palavras.",
        "Se amanhã estiverem roucos, valeu a pena.",
        "A música fica por aqui, por hoje.",
        "É assim que se despede um show!",
        "Vocês fizeram metade do show.",
        "Mais um aplauso, que mereceram.",
    ],
    despedida: &[
        "Obrigado a todos, e boa volta para casa.",
        "Obrigado por vir, e boa noite!",
        "Cuidem-se muito, e até a próxima.",
        "A gente se vê no próximo show.",
        "Voltem para casa cantando.",
        "Peguem suas coisas, mas levem a música.",
        "Descansem, se puderem.",
        "Até a próxima, que tomara que seja logo.",
        "Saiam com calma, que a noite é longa.",
        "Boa noite, e sonhem com música.",
        "As portas se fecham, mas isto se repete quando quiserem.",
        "Um abraço para cada fila. Boa noite!",
    ],
};

/// Una baraja de frases: sale una distinta cada vez hasta que se acaban.
struct Mazo {
    frases: &'static [&'static str],
    quedan: Vec<usize>,
}

impl Mazo {
    fn nuevo(frases: &'static [&'static str]) -> Self {
        Self {
            frases,
            quedan: Vec::new(),
        }
    }

    fn sacar(&mut self, azar: &mut u64) -> &'static str {
        if self.quedan.is_empty() {
            self.quedan = (0..self.frases.len()).collect();
        }
        let i = (splitmix64(azar) % self.quedan.len() as u64) as usize;
        self.frases[self.quedan.swap_remove(i)]
    }
}

/// El título tal como se dice: sin «(en vivo)» ni «- Remastered».
fn dicho(titulo: &str) -> &str {
    let corte = titulo
        .find(['(', '['])
        .filter(|i| *i > 0)
        .unwrap_or(titulo.len());
    let corto = titulo[..corte].split(" - ").next().unwrap_or(titulo).trim();
    if corto.is_empty() {
        titulo.trim()
    } else {
        corto
    }
}

/// Las canciones sin artista en sus etiquetas también dan un concierto.
fn nombrar<'a>(artista: &'a str, idioma: &str) -> &'a str {
    match idioma {
        _ if !sin_artista(artista) => artista,
        "en" => "a surprise artist",
        "pt" => "um artista surpresa",
        _ => "un artista sorpresa",
    }
}

/// Antes de qué canciones se habla: siempre del bis y del cierre; de las demás, una de
/// cada tres, más o menos, y nunca de dos seguidas.
fn se_presenta(papel: PapelCancion, desde_la_ultima: u64, azar: &mut u64) -> bool {
    match papel {
        PapelCancion::Bis => true,
        PapelCancion::Apertura => false,
        PapelCancion::Cierre => desde_la_ultima > 1,
        _ => {
            desde_la_ultima > CADA + 1
                || desde_la_ultima > 1 && splitmix64(azar).is_multiple_of(CADA)
        }
    }
}

/// Todo lo que se dirá en un concierto, en orden. La misma `semilla` dice lo mismo.
#[must_use]
pub fn guion(idioma: &str, cartel: &Cartel, semilla: u64) -> Vec<(Momento, Vec<Linea>)> {
    let t = match idioma {
        "en" => &EN,
        "pt" => &PT,
        _ => &ES,
    };
    let mut azar = semilla;
    let [mut puente, mut entrada, mut cancion] = [t.puente, t.entrada, t.cancion].map(Mazo::nuevo);
    let [mut balada, mut cierre, mut bis] = [t.balada, t.cierre, t.bis].map(Mazo::nuevo);
    let mut silencio = Mazo::nuevo(t.silencio);
    let una = |frases, azar: &mut u64| Mazo::nuevo(frases).sacar(azar);
    let linea = |texto: String| vec![Linea { locutor: 0, texto }];
    let n = cartel.actos.len();
    let mut salida = Vec::new();
    let mut indice = 0;
    for (k, acto) in cartel.actos.iter().enumerate() {
        let mut dice: Vec<String> = Vec::new();
        if k == 0 {
            dice.push(una(t.saludo, &mut azar).to_owned());
            if n > 1 {
                dice.push(una(t.festival, &mut azar).replace("{n}", &n.to_string()));
            } else {
                dice.push(una(t.ambiente, &mut azar).to_owned());
                if acto.canciones.len() >= 5 && splitmix64(&mut azar).is_multiple_of(2) {
                    let cuantas = acto.canciones.len().to_string();
                    dice.push(una(t.cuenta, &mut azar).replace("{cuantas}", &cuantas));
                }
            }
        } else {
            let antes = nombrar(&cartel.actos[k - 1].artista, idioma);
            dice.push(puente.sacar(&mut azar).replace("{antes}", antes));
            if k + 1 == n {
                dice.push(una(t.cabeza, &mut azar).to_owned());
            }
        }
        dice.push(
            entrada
                .sacar(&mut azar)
                .replace("{artista}", nombrar(&acto.artista, idioma)),
        );
        salida.push((Momento::Acto(k), linea(dice.join(" "))));
        let mut desde_la_ultima = 0;
        for (j, c) in acto.canciones.iter().enumerate() {
            desde_la_ultima += 1;
            // Una canción que se escucha en silencio se anuncia: así la sala se calla.
            let solemne = c.caracter == Caracter::Solemne;
            let toca = se_presenta(c.papel, desde_la_ultima, &mut azar);
            if j > 0 && (toca || solemne && desde_la_ultima > 1) {
                desde_la_ultima = 0;
                let mazo = match c.papel {
                    _ if solemne => &mut silencio,
                    PapelCancion::Balada => &mut balada,
                    PapelCancion::Cierre => &mut cierre,
                    PapelCancion::Bis => &mut bis,
                    _ => &mut cancion,
                };
                let texto = mazo.sacar(&mut azar).replace("{titulo}", dicho(&c.titulo));
                salida.push((Momento::Cancion(indice + j), linea(texto)));
            }
        }
        indice += acto.canciones.len();
    }
    let ultimo = cartel
        .actos
        .last()
        .map_or("", |a| nombrar(&a.artista, idioma));
    let texto = format!(
        "{} {}",
        una(t.gracias, &mut azar).replace("{artista}", ultimo),
        una(t.despedida, &mut azar)
    );
    salida.push((Momento::Final, linea(texto)));
    salida
}

#[cfg(test)]
mod pruebas {
    use std::collections::HashSet;

    use super::*;
    use crate::concierto::cartel::{Acto, CancionConcierto};
    use crate::concierto::Escenario;

    fn cartel(actos: usize, canciones: usize) -> Cartel {
        let papel = |i: usize| match i {
            0 => PapelCancion::Apertura,
            _ if i + 1 == canciones => PapelCancion::Bis,
            _ if i + 2 == canciones => PapelCancion::Cierre,
            _ if i % 4 == 2 => PapelCancion::Balada,
            _ => PapelCancion::Cuerpo,
        };
        Cartel {
            actos: (0..actos)
                .map(|a| Acto {
                    artista_id: a as i64,
                    artista: format!("Artista {a}"),
                    telonero: a == 0,
                    escenario: Escenario::Club,
                    minuto: 0,
                    canciones: (0..canciones)
                        .map(|i| CancionConcierto {
                            pista_id: i as i64,
                            titulo: format!("Tema {a}-{i} (En vivo)"),
                            duracion_seg: 200.0,
                            papel: papel(i),
                            energia: 0.5,
                            caracter: Caracter::Animada,
                        })
                        .collect(),
                })
                .collect(),
            duracion_seg: 0.0,
        }
    }

    #[test]
    fn abre_presenta_canciones_y_se_despide_sin_dejar_huecos() {
        for idioma in ["es", "en", "pt"] {
            for semilla in 0..200 {
                let c = cartel(1 + semilla as usize % 5, 16);
                let g = guion(idioma, &c, semilla);
                assert_eq!(g[0].0, Momento::Acto(0));
                assert_eq!(g.last().unwrap().0, Momento::Final);
                assert!(g.iter().any(|(m, _)| *m == Momento::Cancion(15)), "el bis");
                for (_, l) in &g {
                    assert!(!l[0].texto.contains(['{', '}', '(']), "{}", l[0].texto);
                    assert!(l[0].texto.len() < 320, "{}", l[0].texto);
                }
            }
        }
    }

    #[test]
    fn a_una_cancion_solemne_se_le_pide_silencio() {
        for idioma in ["es", "en", "pt"] {
            let mut c = cartel(1, 8);
            c.actos[0].canciones[3].caracter = Caracter::Solemne;
            for semilla in 0..60 {
                let g = guion(idioma, &c, semilla);
                let dice = g.iter().find(|(m, _)| *m == Momento::Cancion(3));
                let antes = g.iter().any(|(m, _)| *m == Momento::Cancion(2));
                assert!(antes || dice.is_some(), "se anuncia");
                if let Some((_, l)) = dice {
                    let fin = " Tema 0-3.";
                    let sin = l[0].texto.strip_suffix(fin).unwrap();
                    let t = [ES.silencio, EN.silencio, PT.silencio].concat();
                    assert!(t.iter().any(|x| x.starts_with(sin)), "{sin}");
                }
            }
        }
    }

    #[test]
    fn a_quien_no_se_conoce_no_se_le_llama_desconocido() {
        let mut c = cartel(2, 6);
        for a in &mut c.actos {
            a.artista = "Desconocido".into();
        }
        for (_, l) in guion("es", &c, 7) {
            assert!(!l[0].texto.contains("Desconocido"), "{}", l[0].texto);
        }
    }

    #[test]
    fn no_repite_en_la_noche_ni_de_una_noche_a_otra() {
        let c = cartel(1, 24);
        let dichas = |s| -> Vec<String> {
            guion("es", &c, s)
                .into_iter()
                .filter(|(m, _)| *m != Momento::Final)
                .map(|(_, l)| l[0].texto.replace(char::is_numeric, ""))
                .collect()
        };
        let una = dichas(1);
        assert_eq!(una.len(), una.iter().collect::<HashSet<_>>().len());
        let aperturas: HashSet<String> = (0..300).map(|s| dichas(s)[0].clone()).collect();
        assert!(aperturas.len() > 250, "{}", aperturas.len());
        assert_eq!(dichas(7), dichas(7));
    }

    #[test]
    fn habla_a_ratos_y_nunca_antes_de_dos_canciones_seguidas_salvo_el_bis() {
        for s in 0..100 {
            let g = guion("es", &cartel(1, 30), s);
            let k: Vec<usize> = g
                .iter()
                .filter_map(|(m, _)| match m {
                    Momento::Cancion(i) => Some(*i),
                    _ => None,
                })
                .collect();
            assert!((7..=17).contains(&k.len()), "{k:?}");
            assert!(k.windows(2).all(|w| w[1] > w[0] + 1 || w[1] == 29), "{k:?}");
        }
    }

    #[test]
    fn los_tres_idiomas_tienen_lo_mismo_que_decir() {
        let largos = |t: &Textos| {
            [
                t.saludo,
                t.ambiente,
                t.festival,
                t.puente,
                t.cabeza,
                t.entrada,
                t.cuenta,
                t.cancion,
                t.balada,
                t.cierre,
                t.bis,
                t.silencio,
                t.gracias,
                t.despedida,
            ]
            .map(<[_]>::len)
        };
        assert_eq!(largos(&ES), largos(&EN));
        assert_eq!(largos(&ES), largos(&PT));
    }
}
