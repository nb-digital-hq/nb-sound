# Registro de decisiones arquitectónicas (ADR)

> **Estado:** Aplicable.

Un ADR documenta una decisión estructural: su contexto, las alternativas evaluadas, lo decidido y sus consecuencias.
Su valor no está en la decisión, sino en conservar **por qué** se tomó.

## Reglas

- Los ADR son **inmutables**. Una decisión que cambia no se edita: se escribe un ADR nuevo que supera al anterior, y
  el anterior se marca como superado con un enlace al nuevo.
- Un ADR sin alternativas rechazadas es un comunicado, no una decisión.
- Si una decisión será difícil de revertir dentro de seis meses, necesita un ADR.

## Índice

| ADR                                         | Título                                                                  | Estado   |
| ------------------------------------------- | ----------------------------------------------------------------------- | -------- |
| [001](001-tech-stack.md)                    | Pila tecnológica                                                        | Aceptado |
| [002](002-no-python.md)                     | Ningún intérprete de Python en tiempo de ejecución                      | Aceptado |
| [003](003-audio-engine.md)                  | Motor de audio embebido en Rust                                         | Aceptado |
| [004](004-data-ownership.md)                | Rust es dueño de los datos                                              | Aceptado |
| [005](005-mobile-contract.md)               | El contrato con NB Sound Mobile queda congelado                         | Aceptado |
| [006](006-add-ons.md)                       | Agregados que se instalan con un clic                                   | Aceptado |
| [007](007-information-architecture.md)      | Arquitectura de información                                             | Aceptado |
| [008](008-design-system.md)                 | Sistema de diseño                                                       | Aceptado |
| [009](009-settings-and-network.md)          | Configuración mínima, secretos en el llavero y una sola puerta de red   | Aceptado |
| [010](010-licensing-model.md)               | Modelo de licencias                                                     | Aceptado |
| [011](011-internationalization.md)          | Tres idiomas, con cambio al momento                                     | Aceptado |
| [012](012-party-mode.md)                    | Modelo de confianza y aislamiento del Modo fiesta                       | Aceptado |
| [013](013-hub-shared-frequency.md)          | La frecuencia de las copias como capacidad compartida con NB Hub        | Aceptado |
| [014](014-hub-link-renewal.md)              | Renovación privada del enlace con NB Hub                                | Aceptado |
| [015](015-hub-managed-install.md)           | Instalación administrada por NB Hub                                     | Aceptado |
| [016](016-hub-catalog.md)                   | Catálogo firmado para NB Hub                                            | Aceptado |
| [017](017-hub-persistent-authorization.md)  | Autorización persistente y local de NB Hub                              | Aceptado |
| [018](018-dj-mashups.md)                    | DJ Mashups, un compositor automático fuera de línea                     | Aceptado |
| [019](019-musical-intelligence.md)          | Inteligencia musical compartida y la partitura de una actuación         | Aceptado |
| [020](020-lyrics-intelligence-safe-mode.md) | Inteligencia lírica, Modo seguro y karaoke persistente                  | Aceptado |
| [021](021-radio.md)                         | Radio, emisoras propias con reloj determinista y radio en vivo opcional | Aceptado |
| [022](022-radio-hosts.md)                   | Locutores con síntesis de voz local                                     | Aceptado |
| [023](023-suite-integration.md)             | Integración con el ecosistema de NB Hub 1.1                             | Aceptado |
| [024](024-lyrics-search.md)                 | Buscar por lo que dicen las letras: versos, significado y temas         | Aceptado |
| [025](025-studio.md)                        | Studio: mejora de sonido, versiones y editor por pistas                 | Aceptado |
| [026](026-musician-mode.md)                 | Modo músico: acordes, partituras y tablaturas                           | Aceptado |
| [027](027-virtual-concert.md)               | Concierto: la música tocada por una banda en 2D o 3D                    | Aceptado |
| [028](028-credits-and-voices.md)            | Créditos y quién canta cada parte                                       | Aceptado |

Plantilla: [000-template.md](000-template.md).
