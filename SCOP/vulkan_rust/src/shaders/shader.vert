//para Compilar: glslc shader.vert -o vert.spv
/*Esto leera la constante VkPushConstantRange, es decir la matriz 4x4
de transformacion y se conecta automaticamente a ella por que en el
codigo el .offset lo puse a 0 (podria haber puesto layout(offset = N) vec4 mvp). Leera 16 por que mat4 le dice que es una matriz de 4x4
mvp es el nombre de la variable que se quiera poner, pero viene de
Model-View-Projection.

Layout es la conexion con el canal
1.  layout es el canal de la GPU donde lo metemos, que tiene hasta 32 canales.
    Por cada canal se puede meter hasta un vec4 (cuatro numeros de color mas alfa o XYZW, etc..) 
    Cada canal de 'out' es independiente del 'in' o sea que dos 0 no chocan por ejemplo

2.  'in' define parametros de entrada al shader
        layout(location = 0) in vec3 inPosition -> mete 3 numeros en la variable inPosition
    'out' es lo que sale (return)
        layout (location = 0) out vec3 outPos -> devuelve un vec3 en una variable llamada outPos 
        
3.  layout(push_constant).. le dice a Vulkan que el dato de tres números
    llega por el canal especial Push Constants (memoria ultra rápida de GPU)
    pensada para datos pequeños que cambian cada frame.
    'uniform' -> es valor constante para todos los vertices. No cambia entre vértices.
    Estas constantes son lanzadas desde vulkan con:
        vkCmdPushConstants() los 16 números de la matriz de transformación.  
    
    Push{mat4 mvp;} push -> define una estructura llamada Push que contiene
    una matriz 4x4 (mat4 mvp), y crea una instancia llamada push para
    acceder a ella en el main con push.mvp.*/
#version 460 //460 = GLSL
layout(location = 0) in vec3 inPosition;
layout(push_constant) uniform Push {
    mat4 mvp;
} push;

layout (location = 0) out vec3 outPos;

void main() {
    gl_Position = push.mvp * vec4(inPosition, 1.0);
    outPos = inPosition;
}

/* 
Esta version es una primera de shader donde definiamos la posicion y 
color dentro del shader:

#version 460

layout(location = 0) in vec3 inPosition;

const vec3 colors[3] = vec3[]
(
    vec3(1.0, 0.0, 0.0), // Red
    vec3(0.0, 1.0, 0.0), // Green
    vec3(0.0, 0.0, 1.0)  // Blue
);

layout (location = 0) out vec3 outColor;

void main() {
    //gl_Position = vec4(inPosition, 1.0);
    gl_Position = vec4(
        inPosition.x / 20.0,
        (inPosition.y + inPosition.z) / 10.0,
        (inPosition.z - inPosition.y) / 10.0 + 0.5,
        1.0
    );
    outColor = vec3(0.8, 0.8, 0.8); //vertices color gris claro
} */
