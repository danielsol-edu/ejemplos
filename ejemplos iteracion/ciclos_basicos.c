#include <stdio.h>

int main(int argc, char *argv[]) {
	int i;
	int limite=100;
	// Revisa si tenemos parámetro y convierte a entero para el for.
	if(argc > 1) {
		limite = atoi(argv[1]);
	}

	//Repetir al menos una vez
	i=limite;
	do {
		printf("Restan: %d\n", i);
		i--;
	} while (i > 0);

	//Repetir mientras se cumpla la condición
	i = 1;
	while (i <= limite) {
		printf("%d\n", i);
		i++;
	}

	for (i = 0; i <= limite-1; i++) {
		printf("%d\n", i);
	}



	return 0;
}
