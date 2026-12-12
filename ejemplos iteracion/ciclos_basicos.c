#include <stdio.h>

int main(int argc, char *argv[]) {
	int i;
	int limite=100;
	if(argc > 1) {
		limite = atoi(argv[1]);
	}

	for (i = 0; i <= limite-1; i++) {
		printf("%d\n", i);
	}

	i = 1;
	while (i <= limite) {
		printf("%d\n", i);
		i++;
	}

	return 0;
}
