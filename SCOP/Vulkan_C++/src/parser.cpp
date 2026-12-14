/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   parser.cpp                                         :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: jrollon- <jrollon-@student.42madrid.com    +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/08/18 11:13:35 by jrollon-          #+#    #+#             */
/*   Updated: 2026/12/14 15:38:59 by jrollon-         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

#include "parser.hpp"


void	store_triangle_points(Obj& obj3D, std::string& sub_token, size_t vertex_number, uint32_t& first, uint32_t& prev){

    int raw_idx = std::stoi(sub_token);
	// Si el índice en el .obj es negativo, se calcula desde el final de los vértices actuales
	uint32_t idx = (raw_idx < 0) 
		? static_cast<uint32_t>(obj3D.get_map_size() + 1 + raw_idx) 
		: static_cast<uint32_t>(raw_idx);

	if (vertex_number == 1){
		first = idx;
	}
	else if (vertex_number == 2){
		prev = idx;
	}
	else {
		// Para el vértice 3, 4, 5... siempre formamos el triángulo (first, prev, idx)
		obj3D.insert_findex(first);
		obj3D.insert_findex(prev);
		obj3D.insert_findex(idx);
		prev = idx; // El actual pasa a ser el previo para el siguiente triángulo
	}
}






void	store_faces(Obj& obj3D, std::istringstream& words, std::string& something){
		std::string	sub_token; //for groups as 1/1/2. tokens = 1, 1, 2
		size_t		vertex_number = 1;
		uint32_t	first = 0;
		uint32_t	prev = 0;
			
		while (words >> something){
			std::istringstream	stream_token(something);
			size_t				num_sub_token = 0;
			
			while (std::getline(stream_token, sub_token, '/')){ //case f 1/1/2 -> vertex/texture/normal. Separator is '/'
				
				//vertex
				if (num_sub_token == 0){
					store_triangle_points(obj3D, sub_token, vertex_number, first, prev);
					num_sub_token++;
				}

				//texture coordinates
				if (num_sub_token == 1){
					
					num_sub_token++;
				}

				//normals
				if (num_sub_token == 2){
					
					num_sub_token++;
				}
				//num_sub_tocken > 2 will be ignored
			}
			vertex_number++;
		}
}

void	store_vertex(Obj& obj3D, std::istringstream& words, std::string& something){
	float		x, y, z;
	
	words >> x >> y >> z;
		if (words >> something) //not necesary data
			return;
		Vect3	aux(x,y,z);
		size_t	num = obj3D.get_map_size();
		obj3D.insert_vert3(num + 1, aux);
}

/*El istrinstream parsea al tipo que se le dice saltandose
los espacios por tokens. si hay fallo dara el iss(words) como falso pero puede
haber basura por ejemplo:
v 1 2 3 8
en ese caso words >> extra seria true y nos salimos por que es linea no valida*/
void	store_obj_data(const std::string& line, Obj& obj3D){
	std::string			type;
	std::istringstream	words(line); //conecta el line con el iss words
	std::string			something;
		
	//reset to come back to beginning
	words.clear(); //clean EOF
	words.seekg(0); //move cursor to beginning
	
	words >> type;
		
	//POINTS	
	if (type == "v")
		store_vertex(obj3D, words, something);

	//FACES
	if (type == "f")
		store_faces(obj3D, words, something);
}
