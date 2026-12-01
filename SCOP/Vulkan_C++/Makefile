NAME = scop
CHECKER = .scop
SDL2 ?= OFF

all: $(CHECKER)
	
$(CHECKER):
	mkdir -p build
	cd build && cmake -DUSE_SDL2=$(SDL2) .. && make
	cp build/$(NAME) .
	touch $(CHECKER)

clean:
	rm -rf build

fclean: clean
	rm -f $(NAME)
	rm -f $(CHECKER)

re: fclean all

.PHONY: all re clean fclean
