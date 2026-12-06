#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <getopt.h>

#include <Mime2Rdf4C.h>
#include <cwalk.h>

#include "CInterfaceClipsSerializer.h"

const char* inputformat = NULL;
const char* inputfile = NULL;

int main(int argc, char *argv[]);
static int parse_args(int argc, char *argv[]);
static int process_input();
static int set_default_inputformat();
static char* load_input_into_memory(const char* filepath);

int main(int argc, char *argv[]){
	int err;
	err = parse_args(argc, argv);
	if (0 != err){
		fprintf(stderr, "parsing args failed\n");
		exit(EXIT_FAILURE);
	}
	if(inputformat == NULL){
		err = set_default_inputformat();
		if(err != 0){
			fprintf(stderr, "Couldnt identify format\n");
			exit(EXIT_FAILURE);
		}
	}
	err = process_input();
	if(err != 0){
		exit(EXIT_FAILURE);
	}
	exit(EXIT_SUCCESS);
}

static int process_input(){
	int err;
	char* input;
	char* ret;
	Mime2Rdf4C_ParserConfig* parser;
	input = load_input_into_memory(inputfile);
	if(input == NULL){
		return 1;
	}
	ClipsSerializer* serializer = ClipsSerializer_new();
	if(serializer == NULL){
		free(input);
		fprintf(stderr, "ERROR ClipsSerializer_new failed\n");
		return 1;
	}
	parser = Mime2Rdf4C_get_parser_from_ext(inputformat);
	if(parser == NULL){
		parser = Mime2Rdf4C_get_parser_from_mediatype(inputformat);
		if(parser == NULL){
			fprintf(stderr, "Inputformat \"%s\" isnt supported\n", inputformat);
			free(input);
			free(ClipsSerializer_finish(serializer));
			return 1;
		}
	}
	err = Mime2Rdf4C_parse(input,
			(TripleHandler*) ClipsSerializer_add, serializer,
			parser);
	free_Mime2Rdf4CParserConfig(parser);
	ret = ClipsSerializer_finish(serializer);
	free(input);
	if(err != 0){
		fprintf(stderr, "ERROR during parsing\n");
		if(ret != NULL){
			fprintf(stderr, "Parsing produced:\n%s\n", ret);
			free(ret);
		}
		return 1;
	}
	if(ret != NULL){
		fprintf(stdout, "%s\n", ret);
		free(ret);
		return 0;
	} else {
		fprintf(stderr, "ClipsSerializer_finish failed to "
				"return output\n");
		return 1;
	}
}

static int set_default_inputformat(){
	inputformat = "ttl";
	return 0;
}

static struct option parse_options[] = {
	{"input", required_argument, NULL, 'i'},
	{"inputformat", required_argument, NULL, 'f'},
        {NULL, 0, NULL, 0}
};

static int parse_args(int argc, char *argv[]){
	int err = 0;
	int c = 0;
	int option_index;
	while(c != -1){
		c = getopt_long(argc, argv, "fi",
				parse_options, &option_index);
		switch(c){
			case -1: //end of arguments
				break;
			case 'f':
				inputformat = optarg;
				break;
			case 'i':
				fprintf(stderr, "inputfile: %s\n", optarg);
				inputfile = optarg;
				break;
			default:
				fprintf(stderr, "unrecognized argument\n");
				err = 1;
				break;
		}
	}
	if (inputfile == NULL){
		return 2;
	}
	return err;
}

static char* load_input_into_memory(const char* filepath){
	char *ret;
	long fsize;
	FILE *f = fopen(filepath, "rb");
	if (f == NULL){
		fprintf(stderr, "Failed to open file %s\n", filepath);
		return NULL;
	}
	fseek(f, 0, SEEK_END);
	fsize = ftell(f);
	rewind(f);
	//fseek(f, 0, SEEK_SET);  /* same as rewind(f); */

	ret = malloc(fsize + 1);
	fread(ret, fsize, 1, f);
	ret[fsize] = 0;
	fclose(f);
	return ret;
}
