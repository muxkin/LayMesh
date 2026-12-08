let cm6Promise = null;
let compositorPromise = null;
let transitionsModulePromise = null;

export function loadCm6() {
  if (!cm6Promise) cm6Promise = import(/* @vite-ignore */ '/staged/cm6.mjs');
  return cm6Promise;
}

export function loadWebGLCompositor() {
  if (!compositorPromise) {
    compositorPromise = import(/* @vite-ignore */ '/staged/live/webgl-compositor.mjs').then(
      (m) => m.WebGL2LayerCompositor
    );
  }
  return compositorPromise;
}

export function loadDirectTransitions() {
  if (!transitionsModulePromise) {
    transitionsModulePromise = import(/* @vite-ignore */ '/staged/live/presentation-transitions.mjs').then(
      (m) => m.DirectWebGL2Transitions
    );
  }
  return transitionsModulePromise;
}
