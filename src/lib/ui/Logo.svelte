<!--
  @component
  La marca de NB Sound: el logotipo oficial con sus colores de origen (`NB_Sound.svg`).

  Conserva siempre el borgoña y el marfil oficiales sobre cualquier tema (claro u
  oscuro) y lenguaje de diseño para mantener la coherencia visual de la suite.
  El tamaño lo da quien la usa con `--logo-tamano`.
-->
<img class="logo" src="/NB_Sound.svg" alt="" draggable="false" />

<style>
  .logo {
    display: block;
    flex-shrink: 0;
    width: var(--logo-tamano, 4rem);
    height: var(--logo-tamano, 4rem);
    border-radius: var(--ns-radio-pleno);
    transition:
      width var(--ns-duracion-corta) var(--ns-curva),
      height var(--ns-duracion-corta) var(--ns-curva);
  }
</style>
