/** Control de consentimiento de la capa global diferida, sin bloquear la carcasa. */
import { alCambiarEnlaceHub, estadoEnlaceHub } from './ipc/hub.ts';

export async function iniciarSolicitudHub(mostrar: () => void): Promise<() => void> {
  let activo = true;
  let mostrado = false;
  const comprobar = async () => {
    if (!activo || mostrado) return;
    const estado = await estadoEnlaceHub();
    if (activo && estado.pendiente && !mostrado) {
      mostrado = true;
      mostrar();
    }
  };
  const soltar = await alCambiarEnlaceHub(() => {
    void comprobar().catch(() => {});
  });
  void comprobar().catch(() => {});
  return () => {
    activo = false;
    soltar();
  };
}
