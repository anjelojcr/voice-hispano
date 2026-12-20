Carpeta de modelos locales de Conversión de Voz por IA (.onnx)
================================================================

Coloca aquí tus propios modelos de conversión de voz en formato ONNX
(por ejemplo, modelos entrenados por ti o de licencia abierta para
LLVC, StreamVC o RVC exportado a ONNX).

Cómo funciona en VoiceStudio:
1. Copia cualquier archivo *.onnx (y opcionalmente un .json con metadatos)
   dentro de esta carpeta (D:\voice_mod\models).
2. En la app abre la pestaña "Modelos IA (.onnx)" y pulsa "Recargar".
3. El motor de audio ejecuta el modelo en un hilo ConsumerProducer separado
   (aislado del callback WASAPI en tiempo real) cuando compilas con:
     cargo tauri dev -- --features ai-onnx

Nota: Este proyecto no incluye pesos ni voces clonadas de celebridades o
personajes con derechos de autor.
