/*Recibimos por canal 0, el outPos y vamos a meterlo en 'inPos' 
1.	Para hacer el dibujo de diferentes colores por triángulos usamos
	el gl_PrimetiveID que dará un 0 al primer triángulo, 1 al segundo
	y así que vaya cargando. Al hacer el módulo haremos grupos de 5 colores 

2.	Para las normales, definimos un vec3 (tres numeros), para saber hacia
	donde mira la cara, debemos mirar cuanto cambia la posición horizontalmente
	y verticalmente con dFdx y dFdy.
	
	normalize(cross(dx, dy)) -> es un vector normal perpendicular hacia
	afuera de la cara y ajusta su longitud a 1.0

*/

#version 460

layout(location = 0) in vec3 inPos;
layout(location = 0) out vec4 fragColor;

void main()
{
	vec3 dx = dFdx(inPos);
	vec3 dy = dFdy(inPos);
	vec3 normal = normalize(cross(dx, dy));
	normal = normal * 0.5 + 0.5; //convierte -1.0 en 0.0 y 1.0 en 1.0
	fragColor = vec4(normal, 1.0);
	
	//float color = float(gl_PrimitiveID % 5) / 5.0;
	//color = color * 0.6 + 0.2; //normaliza entre 0.2-0.8
	//fragColor = vec4(vec3(color), 1.0);
}
