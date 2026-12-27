# Licencias de los modelos

> **Estado:** Aplicable.

Salvo uno, los modelos no viajan en el instalador: son [agregados](../adr/006-add-ons.md) que la persona instala con un clic, y
cada uno conserva su licencia. Instalar un agregado es aceptar las condiciones de los componentes que lleva.

| Agregado                                                                                                           | Componente                                                                                                                                             | Licencia                                                         | Origen                                                                                                                                    |
| ------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Karaoke                                                                                                            | `htdemucs` (Meta), exportado a ONNX en fp16                                                                                                            | MIT                                                              | `facebookresearch/demucs`                                                                                                                 |
| Análisis musical                                                                                                   | MusiCNN y sus cabezas de clasificación (Music Technology Group, Universitat Pompeu Fabra), exportados a ONNX                                           | Creative Commons BY-NC, **uso no comercial**                     | Modelos de Essentia                                                                                                                       |
| Pedidos al DJ en tus palabras                                                                                      | `all-MiniLM-L6-v2` y su tokenizador, exportados a ONNX                                                                                                 | Apache-2.0                                                       | `sentence-transformers`                                                                                                                   |
| Letras: modelos Tiny, Base, Small, Medium y Large v3 Turbo                                                         | Whisper (OpenAI), exportado a ONNX por `onnx-community` (codificador fp32, decodificador int8), con su tokenizador                                     | MIT                                                              | `openai/whisper`; exportaciones `onnx-community/whisper-*_timestamped` en una revisión fija                                               |
| Traducción de letras: básica                                                                                       | Opus-MT `opus-mt-ROMANCE-en` y `opus-mt-en-ROMANCE` (Helsinki-NLP, Universidad de Helsinki), exportados a ONNX (int8) por `Xenova`, con su tokenizador | Apache-2.0                                                       | `Helsinki-NLP/opus-mt-*`; exportaciones `Xenova/opus-mt-*` en una revisión fija                                                           |
| Traducción de letras: más idiomas                                                                                  | Opus-MT `opus-mt-mul-en` (Helsinki-NLP), exportado a ONNX (int8) por `Xenova`                                                                          | Apache-2.0                                                       | `Helsinki-NLP/opus-mt-mul-en`; exportación `Xenova/opus-mt-mul-en` en una revisión fija                                                   |
| Traducción de letras: MADLAD-400                                                                                   | MADLAD-400 3B MT (Google), exportado a ONNX (int8, decodificador unido)                                                                                | Apache-2.0 (modelo); la exportación se publica como MIT          | `google/madlad400-3b-mt`; exportación `Serkan007/Google-madlad400-3b-mt-onnx-Merged`, revisión `07995f71064c43f2073f30b5daf1f0d0bfd2e2a7` |
| Letras: búsqueda por significado                                                                                   | `paraphrase-multilingual-MiniLM-L12-v2` y su tokenizador, exportados a ONNX (int8) por `Xenova`                                                        | Apache-2.0                                                       | `sentence-transformers`; exportación `Xenova/…`, revisión `2c4055b12046f11709e9df2c122e59ffbdc2f900`                                      |
| Quién canta: distinguir las voces                                                                                  | CAM++ (3D-Speaker, Alibaba), entrenado con VoxCeleb y exportado a ONNX por `sherpa-onnx`                                                               | Apache-2.0                                                       | `modelscope/3D-Speaker`; exportación `3dspeaker_speech_campplus_sv_en_voxceleb_16k.onnx` de `k2-fsa/sherpa-onnx`                          |
| Modo músico: notas                                                                                                 | Basic Pitch (Spotify), exportado a ONNX                                                                                                                | Apache-2.0                                                       | `spotify/basic-pitch`                                                                                                                     |
| Aceleración por GPU (Linux, NVIDIA)                                                                                | ONNX Runtime con CUDA                                                                                                                                  | MIT                                                              | Microsoft                                                                                                                                 |
| Locutores de Radio (17 voces, 1.1)                                                                                 | Voces VITS en formato Piper, en ONNX, con su tabla de fonemas                                                                                          | Ver «Las voces de los locutores»                                 | `rhasspy/piper-voices`, revisión `97f2183611472245675bc257b5849a85ad0e853e`                                                               |
| Locutores en inglés, y nombres en inglés con voces en español y portugués (un extracto va dentro de la aplicación) | CMU Pronouncing Dictionary                                                                                                                             | BSD-2-Clause                                                     | Carnegie Mellon University, vía `rhasspy/piper-voices`                                                                                    |
| Aceleración por GPU (Linux, NVIDIA)                                                                                | CUDA Runtime, cuBLAS, cuFFT, cuRAND y cuDNN                                                                                                            | Licencias de NVIDIA, que permiten redistribuir estas bibliotecas | NVIDIA                                                                                                                                    |

## Los modelos que vienen incluidos

YuNet (`face_detection_yunet`, OpenCV Zoo, 230 KB) encuentra dónde está la cara en la foto de un artista, para elegir una
foto donde se le vea y vestir a su personaje en [Concierto](../adr/027-virtual-concert.md). Licencia MIT, junto al modelo
en `src-tauri/modelos/`. Solo da la posición de la cara: no reconoce ni compara a nadie.

El segmentador de selfis de varias clases de MediaPipe (`selfie_multiclass_256x256`, Google, 8 MB) dice qué es pelo,
piel, ropa o accesorio en esa misma foto, para dibujar al personaje. Licencia Apache-2.0, junto al modelo. Va pasado de
TFLite a ONNX, sin cambiar sus pesos.

Ninguno de los dos entra al repositorio: `pnpm binarios` los descarga con su SHA-256 fijado.

## La traducción de letras

La detección del idioma de cada verso usa `lingua` (Apache-2.0), compilada dentro de la aplicación con los modelos de
doce idiomas. Los traductores son agregados: el básico se descarga solo en segundo plano (si los servicios en línea
están permitidos) y los otros dos se piden en Ajustes > Agregados. Se descartaron NLLB y SeamlessM4T (CC-BY-NC) y
los modelos con licencias de uso restringido. Opus-MT y MADLAD-400 se atribuyen en
[THIRD-PARTY-NOTICES.md](../../THIRD-PARTY-NOTICES.md).

## El agregado de análisis musical

Los modelos del MTG se licencian para uso no comercial. Cambiar su formato a ONNX es una modificación técnica que la
propia licencia permite y no produce una obra derivada. El agregado se distribuye con su atribución y su licencia, y
quien lo instala acepta usarlo sin fines comerciales; que NB Sound sea gratuito no basta para que un uso concreto lo
sea. Sin este agregado la aplicación funciona entera: el DJ y las listas usan los rasgos básicos de cada canción.

Ninguna oferta comercial de NB Digital incluye estos modelos.

## Las voces de los locutores

Agregados opcionales desde la 1.1 ([ADR-022](../adr/022-radio-hosts.md)). Cada voz se descarga, con hash SHA-256 y
tamaño fijos, a la carpeta compartida de modelos de la suite. Solo se aceptan voces cuyo conjunto de datos permite
el uso comercial: se descartaron las entrenadas con datos CC-BY-NC, con licencia «no comercial» o sin licencia clara.
El fonemizador es código propio (no se usa eSpeak NG, que es GPL-3.0).

| Agregado      | Voz                                 | Licencia de los datos              | Atribución                                                  |
| ------------- | ----------------------------------- | ---------------------------------- | ----------------------------------------------------------- |
| `voz-es-es-1` | es_ES davefx (medium)               | CC0                                | No requerida                                                |
| `voz-es-es-2` | es_ES carlfm (medium)               | Dominio público                    | No requerida                                                |
| `voz-es-es-3` | es_ES sharvard (medium, hablante 1) | CC BY 3.0                          | Corpus Sharvard, Universidad de Edimburgo                   |
| `voz-es-mx-1` | es_MX ald (medium)                  | Unlicense                          | No requerida                                                |
| `voz-es-mx-2` | es_MX claude (high)                 | Apache 2.0                         | Voz «claude» del proyecto Piper-TTS-Spanish                 |
| `voz-en-us-1` | en_US kristin (medium)              | Dominio público (LibriVox)         | No requerida                                                |
| `voz-en-us-2` | en_US norman (medium)               | Dominio público (LibriVox)         | No requerida                                                |
| `voz-en-us-3` | en_US ljspeech (medium)             | Dominio público (LJ Speech)        | No requerida                                                |
| `voz-en-us-4` | en_US joe (medium)                  | CC0                                | No requerida                                                |
| `voz-en-us-5` | en_US john (medium)                 | Dominio público (LibriVox)         | No requerida                                                |
| `voz-en-gb-1` | en_GB cori (medium)                 | CC BY 4.0 (Hi-Fi TTS)              | Hi-Fi Multi-Speaker English TTS Dataset (Bakhturina et al.) |
| `voz-en-gb-2` | en_GB alba (medium)                 | CC BY 4.0 (base Hi-Fi TTS, CC BY)  | Corpus Alba, Universidad de Edimburgo; base Hi-Fi TTS       |
| `voz-en-gb-3` | en_GB vctk (medium, hablante 9)     | CC BY 4.0 (base Hi-Fi TTS, CC BY)  | CSTR VCTK Corpus, Universidad de Edimburgo; base Hi-Fi TTS  |
| `voz-pt-br-1` | pt_BR cadu (medium)                 | CC0                                | No requerida                                                |
| `voz-pt-br-2` | pt_BR jeff (medium)                 | CC0                                | No requerida                                                |
| `voz-pt-br-3` | pt_BR faber (medium)                | CC0 (afinada desde una base CC BY) | Base de la voz: conjunto Hi-Fi TTS                          |
| `voz-pt-pt-1` | pt_PT tugão (medium)                | CC0                                | No requerida                                                |

Se revisaron y descartaron (licencia no apta: compartir igual, no comercial, todos los derechos reservados o sin
licencia clara): es_AR daniela, en_GB alan, northern_english_male, southern_english_female, semaine, jenny_dioco,
en_US hfc_female, hfc_male, ryan, amy, kusal y l2arctic. pt_BR edresson (CC BY 4.0) se probó y no entra: en la prueba
de escucha habla un 40 % más lento que las demás y con pausas de más. No hay voces femeninas de portugués con
licencia apta en el catálogo de Piper.

El código de Piper no se incluye ni se copia: NB Sound ejecuta el modelo ONNX con ONNX Runtime y su propio código.
