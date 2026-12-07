/***************************************************************************

	Author			:Charles B. Cossé 
	
	Website			:http://www.asymptopia.org
	
	Email			:ccosse@gmail.com
					
	Copyright		:(C) 2001-2008 Asymptopia Software.
	
	Package			:Asymptopia Math Crossword Builder
	
	Version			:2.8
	
	License			:Gnu Public License (GPL)
	
	pt-BR Translator:	Jorge Barros de Abreu
					:	Asymptopia Gerador de Palavras Cruzadas Matemáticas
						http://usr.solar.com.br/~ficmatin

 ***************************************************************************/

var author="Charles B. Cossé";
var company="Asymptopia Software | Software@theLimit";
var website="http://www.asymptopia.org";
var ptBRtranslator="Pt-Br Translation: Jorge Barros de Abreu";
var ptBRwebsite="http://usr.solar.com.br/~ficmatin";
var de_translator="Deutsch Translation: Ronny Standtke";
var de_website="http://pauker.sourceforge.net";
var es_translator="Traducción al Español: Fernando Sancho";
var es_website="https://educacion.castillalamancha.es/educamosclm";

var LangOptions=new Array("Português do Brasil","English","Italiano","Deutsch","Kiswahili","Español","Français");
var LangPrefixes=new Array("ptbr","en","it","de","sw","es","fr");

var ptbr_gbvalue="Generate!";
var en_gbvalue="Generate!";
var it_gbvalue="Generare!";
var de_gbvalue="Erzeugen";
var sw_gbvalue="Fanyiza!";
var es_gbvalue="¡Generar!";
var fr_gbvalue="Générer!";

var ptbr_advise1value="Está havendo dificuldade para ajustar suas palavras à grade";
var en_advise1value="Bailing Out! There was difficulty fitting your words to the grid";
var it_advise1value="Bailing Out! C'era difficoltà di montaggio le sue parole alla rete";
var de_advise1value="Gebe auf! Es gab Schwierigkeiten, Ihre Wörter in das Gitter einzupassen.";
var sw_advise1value="Bailing Out! There was difficulty fitting your words to the grid (need translation)";
var es_advise1value="¡Restaurando! Hubo dificultades ajustando las palabras a la cuadrícula";
var fr_advise1value="Acculer Out! Difficulté Il a été l'installation de vos paroles au réseau";


var ptbr_advise2value="Você não pressionou o botão \"Adicionar\" no painel Configurar!";
var en_advise2value="You did not press the \"ADD\" button in the ConfigPanel!";
var it_advise2value="Non hai premere il \"ADD \" nel pulsante di Controllo!";
var de_advise2value="Sie haben den \"Hinzufügen\"-Knopf in den Einstellungen nicht gedrückt!";
var sw_advise2value="You did not press the \"ADD\" button in the ConfigPanel! (need translation)";
var es_advise2value="No presionó el botón \"ADD \" en el panel de configuración!";
var fr_advise2value="Vous n'avez pas la presse \"ajouter \" dans le ConfigPanel!";


var ptbr_nstr=new Array("zero","um","dois","três","quatro","cinco","seis","sete","oito","nove","dez","onze","doze","treze","quatorze","quinze","dezesseis","dezessete","dezoito","dezenove","vinte","vinte-e-um","vinte-e-dois","vinte-e-três","vinte-e-quatro","vinte-e-cinco","vinte-e-seis","vinte-e-sete","vinte-e-oito","vinte-e-nove","trinta","trinta-e-um","trinta-e-dois","trinta-e-três","trinta-e-quatro","trinta-e-cinco","trinta-e-seis","trinta-e-sete","trinta-e-oito","trinta-e-nove","quarenta","quarenta-e-um","quarenta-e-dois","quarenta-e-três","quarenta-e-quatro","quarenta-e-cinco","quarenta-e-seis","quarenta-e-sete","quarenta-e-oito","quarenta-e-nove","cinqüenta","cinqüenta-e-um","cinqüenta-e-dois","cinqüenta-e-três","cinqüenta-e-quatro","cinqüenta-e-cinco","cinqüenta-e-seis","cinqüenta-e-sete","cinqüenta-e-oito","cinqüenta-e-nove","secenta","secenta-e-um","secenta-e-dois","secenta-e-três","secenta-e-quatro","secenta-e-cinco","secenta-e-seis","secenta-e-sete","secenta-e-oito","secenta-e-nove","setenta","setenta-e-um","setenta-e-dois","setenta-e-três","setenta-e-quatro","setenta-e-cinco","setenta-e-seis","setenta-e-sete","setenta-e-oito","setenta-e-nove","oitenta","oitenta-e-um","oitenta-e-dois","oitenta-e-três","oitenta-e-quatro","oitenta-e-cinco","oitenta-e-seis","oitenta-e-sete","oitenta-e-oito","oitenta-e-nove","noventa","noventa-e-um","noventa-e-dois","noventa-e-três","noventa-e-quatro","noventa-e-cinco","noventa-e-seis","noventa-e-sete","noventa-e-oito","noventa-e-nove");
var en_nstr=new Array("zero","one","two","three","four","five","six","seven","eight","nine","ten","eleven","twelve","thirteen","fourteen","fifteen","sixteen","seventeen","eighteen","nineteen","twenty","twenty-one","twenty-two","twenty-three","twenty-four","twenty-five","twenty-six","twenty-seven","twenty-eight","twenty-nine","thirty","thirty-one","thirty-two","thirty-three","thirty-four","thirty-five","thirty-six","thirty-seven","thirty-eight","thirty-nine","forty","forty-one","forty-two","forty-three","forty-four","forty-five","forty-six","forty-seven","forty-eight","forty-nine","fifty","fifty-one","fifty-two","fifty-three","fifty-four","fifty-five","fifty-six","fifty-seven","fifty-eight","fifty-nine","sixty","sixty-one","sixty-two","sixty-three","sixty-four","sixty-five","sixty-six","sixty-seven","sixty-eight","sixty-nine","seventy","seventy-one","seventy-two","seventy-three","seventy-four","seventy-five","seventy-six","seventy-seven","seventy-eight","seventy-nine","eighty","eighty-one","eighty-two","eighty-three","eighty-four","eighty-five","eighty-six","eighty-seven","eighty-eight","eighty-nine","ninety","ninety-one","ninety-two","ninety-three","ninety-four","ninety-five","ninety-six","ninety-seven","ninety-eight","ninety-nine");
var it_nstr=new Array("zero","uno","due","tre","quattro","cinque","sei","sette","otto","nove","dieci","undici","dodici","tredici","quattordici","quindici","sedici","diciassette","diciotto","diciannove","venti","venti-one","venti-due","venti-tre","venti-quattro","venti-cinque","venti-sei","venti-sette","venti-otto","venti-nove","trenta","trenta-one","trenta-due","trenta-tre","trenta-quattro","trenta-cinque","trenta-sei","trenta-sette","trenta-otto","trenta-nove","quaranta","quaranta-one","quaranta-due","quaranta-tre","quaranta-quattro","quarantacinque","quaranta-sei","quaranta-sette","quaranta-otto","quaranta-nove","cinquanta","cinquanta-one","cinquanta-due","cinquanta-tre","cinquanta-quattro","cinquanta-cinque","cinquanta-sei","cinquanta-sette","cinquanta-otto","cinquanta-nove","sessanta","sessanta-one","sessanta-due","sessanta-tre","sessanta-quattro","sessanta-cinque","sessanta-sei","sessanta-sette","sessanta-otto","sessanta-nove","settanta","settanta-one","due-settanta","settanta-tre","settanta-quattro","settanta-cinque","settanta-sei","settanta-sette","settanta-otto","settanta-nove","ottanta","ottanta-one","ottantadue","ottanta-tre","ottanta-quattro","ottanta-cinque","ottanta-sei","ottanta-sette","ottanta-otto","ottanta-nove","novanta","novanta-one","novanta-due","novanta-tre","novanta-quattro","novanta-cinque","novanta-sei","novanta-sette","novanta-otto","novanta-nove");
var de_nstr=new Array("null","eins","zwei","drei","vier","fünf","sechs","sieben","acht","neun","zehn","elf","zwölf","dreizehn","vierzehn","fünfzehn","sechzehn","siebzehn","achtzehn","neunzehn","zwanzig","einundzwanzig","zweiundzwanzig","dreiundzwanzig","vierundzwanzig","fünfundzwanzig","sechsundzwanzig","siebenundzwanzig","achtundzwanzig","neunundzwanzig","dreißig","einunddreißig","dreißig-zwei","dreiunddreißig","vierunddreißig","fünfunddreißig","sechsunddreißig","siebenunddreißig","achtunddreißig","neununddreißig","vierzig","einundvierzig","zweiundvierzig","dreiundvierzig","vierundvierzig","fünfundvierzig","sechsundvierzig","siebenundvierzig","achtundvierzig","vierzig-neun","fünfzig","einundfünfzig","zweiundfünfzig","dreiundfünfzig","vierundfünfzig","fünfundfünfzig","sechsundfünfzig","siebenundfünfzig","achtundfünfzig","neunundfünfzig","sechzig","einundsechzig","zweiundsechzig","dreiundsechzig","vierundsechzig","fünfundsechzig","sechsundsechzig","siebenundsechzig","achtundsechzig","neunundsechzig","siebzig","einundsiebzig","zweiundsiebzig","dreiundsiebzig","vierundsiebzig","siebzig-fünf","sechsundsiebzig","siebenundsiebzig","achtundsiebzig","neunundsiebzig","achtzig","einundachtzig","zweiundachtzig","dreiundachtzig","vierundachtzig","fünfundachtzig","sechsundachtzig","siebenundachtzig","achtundachtzig","neunundachtzig","neunzig","einundneunzig","zweiundneunzig","dreiundneunzig","vierundneunzig","fünfundneunzig","sechsundneunzig","siebenundneunzig","achtundneunzig","neunundneunzig");
var sw_nstr=new Array("mwanzo","moja","mbili","tatu","nne","tano","sita","saba","nane","tisa","kumi","kumi-na-moja","kumi-na-mbili","kumi-na-tatu","kumi-na-nne","kumi-na-tano","kumi-na-sita","kumi-na-saba","kumi-na-nane","kumi-na-tisa","ishirini","ishirini-na-moja","ishirini-na-mbili","ishirini-na-tatu","ishirini-na-nne","ishirini-na-tano","ishirini-na-sita","ishirini-na-saba","ishirini-na-nane","ishirini-na-tisa","thelathini","thelathini-na-moja","thelathini-na-mbili","thelathini-na-tatu","thelathini-na-nne","thelathini-na-tano","thelathini-na-sita","thelathini-na-saba","thelathini-na-nane","thelathini-na-tisa","arobaini","arobaini-na-moja","arobaini-na-mbili","arobaini-na-tatu","arobaini-na-nne","arobaini-na-tano","arobaini-na-sita","arobaini-na-saba","arobaini-na-nane","arobaini-na-tisa","hamsini","hamsini-na-moja","hamsini-na-mbili","hamsini-na-tatu","hamsini-na-nne","hamsini-na-tano","hamsini-na-sita","hamsini-na-saba","hamsini-na-nane","hamsini-na-tisa","sitini","sitini-na-moja","sitini-na-mbili","sitini-na-tatu","sitini-na-nne","sitini-na-tano","sitini-na-sita","sitini-na-saba","sitini-na-nane","sitini-na-tisa","sabini","sabini-na-moja","sabini-na-mbili","sabini-na-tatu","sabini-na-nne","sabini-na-tano","sabini-na-sita","sabini-na-saba","sabini-na-nane","sabini-na-tisa","themanini","themanini-na-moja","themanini-na-mbili","themanini-na-tatu","themanini-na-nne","themanini-na-tano","themanini-na-sita","themanini-na-saba","themanini-na-nane","themanini-na-tisa","tisini","tisini-na-moja","tisini-na-mbili","tisini-na-tatu","tisini-na-nne","tisini-na-tano","tisini-na-sita","tisini-na-saba","tisini-na-nane","tisini-na-tisa");
var es_nstr=new Array("cero","uno","dos","tres","cuatro","cinco","seis","seite","ocho","nueve","diez","once","doce","trece","catorce","quince","dieciséis","diecisiete","dieciocho","diecinueve","veinte","veintiuno","veintidos","veintitrés","veinticuatro","veinticinco","veintiséis","veintisiete","veintiocho","veintinueve","treinta","treinta-y-uno","treinta-y-dos","treinta-y-tres","treinta-y-cuatro","treinta-y-cinco","treinta-y-seis","treinta-y-seite","treinta-y-ocho","treinta-y-nueve","cuarenta","cuarenta-y-uno","cuarenta-y-dos","cuarenta-y-tres","cuarenta-y-cuatro","cuarenta-y-cinco","cuarenta-y-seis","cuarenta-y-seite","cuarenta-y-ocho","cuarenta-y-nueve","cincuenta","cincuenta-y-uno","cincuenta-y-dos","cincuenta-y-tres","cincuenta-y-cuatro","cincuenta-y-cinco","cincuenta-y-seis","cincuenta-y-seite","cincuenta-y-ocho","cincuenta-y-nueve","sesenta","sesenta-y-uno","sesenta-y-dos","sesenta-y-tres","sesenta-y-cuatro","sesenta-y-cinco","sesenta-y-seis","sesenta-y-seite","sesenta-y-ocho","sesenta-y-nueve","setenta","setenta-y-uno","setenta-y-dos","setenta-y-tres","setenta-y-cuatro","setenta-y-cinco","setenta-y-seis","setenta-y-seite","setenta-y-ocho","setenta-y-nueve","ochenta","ochenta-y-uno","ochenta-y-dos","ochenta-y-tres","ochenta-y-cuatro","ochenta-y-cinco","ochenta-y-seis","ochenta-y-seite","ochenta-y-ocho","ochenta-y-nueve","noventa","noventa-y-uno","noventa-y-dos","noventa-y-tres","noventa-y-cuatro","noventa-y-cinco","noventa-y-seis","noventa-y-seite","noventa-y-ocho","noventa-y-nueve");
var fr_nstr=new Array("zéro","un","deux","trois","quatre","cinq","six","sept","huit","neuf","dix","onze","douze","treize","quatorze","quinze","seize","dix-sept","dix-huit","dix-neuf","vingt","vingt-et-un","vingt-deux","vingt-trois","vingt-quatre","vingt-cinq","vingt-six","vingt-sept","vingt-huit","vingt-neuf","trente","trente-et-un","trente-deux","trente-trois","trente-quatre","trente-cinq","trente-six","trente-sept","trente-huit","trente-neuf","quarante","quarante-et-un","quarante-deux","quarante-trois","quarante-quatre","quarante-cinq","quarante-six","quarante-sept","quarante-huit","quarante-neuf","cinquante","cinquante-et-un","cinquante-deux","cinquante-trois","cinquante-quatre","cinquante-cinq","cinquante-six","cinquante-sept","cinquante-huit","cinquante-neuf","soixante","soixante-et-un","soixante-deux","soixante-trois","soixante-quatre","soixante-cinq","soixante-six","soixante-sept","soixante-huit","soixante-neuf","soixante-dix","soixante-et-onze","soixante-douze","soixante-treize","soixante-quatorze","soixante-quinze","soixante-seize","soixante-dix-sept","soixante-dix-huit","soixante-dix-neuf","quatre-vingt","quatre-vingt-un","quatre-vingt-deux","quatre-vingt-trois","quatre-vingt-quatre","quatre-vingt-cinq","quatre-vingt-six","quatre-vingt-sept","quatre-vingt-huit","quatre-vingt-neuf","quatre-vingt-dix","quatre-vingt-onze","quatre-vingt-douze","quatre-vingt-treize","quatre-vingt-quatorze","quatre-vingt-quinze","quatre-vingt-seize","quatre-vingt-dix-sept","quatre-vingt-dix-huit","quatre-vingt-dix-neuf");

var ptbr_mathColumns=new Array("Compatibilidade","Modo","MinVal","MaxVal","Ação");
var en_mathColumns=new Array("Capability","Mode","MinVal","MaxVal","Action");
var it_mathColumns=new Array("Capacità", "Modo", "MinVal", "MaxVal", "Azione");
var de_mathColumns=new Array("Fähigkeit", "Modus", "Minimum", "Maximum", "Aktion");
var sw_mathColumns=new Array("Nguvu","Mode","MinVal","MaxVal","Action");
var es_mathColumns=new Array("Capacidad","Modo","Min","Max","Acción");
var fr_mathColumns=new Array("Capabilité","Modalité","MinVal","MaxVal","Action");

var ptbr_capabilities=new Array("adição", "subtração", "multiplicação", "álgebra", "frações");
var en_capabilities=new Array("addition","subtraction","multiplication","algebra","fractions");
var it_capabilities=new Array("Oltre", "sottrazione", "moltiplicazione", "algebra", "frazioni");
var de_capabilities=new Array("Addition", "Subtraktion", "Multiplikation", "Algebra", "Brüche");
var sw_capabilities=new Array("taz","toa","kuzidisha","hesabu","sehemu");
var es_capabilities=new Array("adición","substracción","multiplicación","álgebra","fracciones");
var fr_capabilities=new Array("addition","soustraction","multiplication","algèbre","fractions");

var ptbr_gbValue="Gerar!";
var en_gbValue="Generate!";
var it_gbValue="Generate!";
var de_gbValue="Erzeugen";
var sw_gbValue="Fanyiza!";
var es_gbValue="¡Generar!";
var fr_gbValue="Générer!";

var ptbr_formatLabelTxt="Formato = Palavra:Dica (Pressione o Botão Adicionar)";
var en_formatLabelTxt="Format = Word:Hint (Hit Add Button To Load)";
var it_formatLabelTxt="Word:Suggerimento (Pulsante Aggiungi per caricare)";
var de_formatLabelTxt="Format=Wort:Hinweis(Wenn fertig,\"Hinzufügen\"-Knopf drücken)";
var sw_formatLabelTxt="Format = Word:Hint (Hit Add Button To Load)";
var es_formatLabelTxt="Formato = \"Palabra:Pista\" (Pulse el botón \"Agregar\" para cargar)";
var fr_formatLabelTxt="Mots:Signes (\"Ajouter\" pour charger)";

var ptbr_wordsLabelTxt="Palavras:Dicas nessa coluna foram inseridas";
var en_wordsLabelTxt="Words:Hints in this column have been loaded";
var it_wordsLabelTxt="Parole: Consigli in questa colonna sono stati caricati";
var de_wordsLabelTxt="Wörter:Hinweise in dieser Rubrik wurden geladen";
var sw_wordsLabelTxt="Words:Hints in this column have been loaded";
var es_wordsLabelTxt="Duplas \"Palabra:Pista\" que se han cargado en esta columna";
var fr_wordsLabelTxt="Mots:Signes dans cette colonne ont été chargées";

var ptbr_addButtonTxt="Adicionar";
var en_addButtonTxt="Add";
var it_addButtonTxt="Aggiungere";
var de_addButtonTxt="Hinzufügen";
var sw_addButtonTxt="Tia Zaidi";
var es_addButtonTxt="Agregar";
var fr_addButtonTxt="Ajouter";

var ptbr_removeButtonTxt="Remover";
var en_removeButtonTxt="Remove";
var it_removeButtonTxt="Rimuovere";
var de_removeButtonTxt="Entfernen";
var sw_removeButtonTxt="Ondoa";
var es_removeButtonTxt="Eliminar";
var fr_removeButtonTxt="Supprimer";

var ptbr_numRowsTxt="número de linhas";
var en_numRowsTxt="number of rows";
var it_numRowsTxt="numero di righe";
var de_numRowsTxt="Anzahl der Zeilen";
var sw_numRowsTxt="msafa ngapi";
var es_numRowsTxt="número de líneas";
var fr_numRowsTxt="nombre de lignes";

var ptbr_numColsTxt="número de colunas";
var en_numColsTxt="number of columns";
var it_numColsTxt="numero di colonne";
var de_numColsTxt="Anzahl der Spalten";
var sw_numColsTxt="kwenda juu ngapi";
var es_numColsTxt="número de columnas";
var fr_numColsTxt="nombre de colonnes";

var ptbr_setButtonTxt="Escolher";
var en_setButtonTxt="Set";
var it_setButtonTxt="Insieme";
var de_setButtonTxt="Festlegen";
var sw_setButtonTxt="Weka";
var es_setButtonTxt="Establecer";
var fr_setButtonTxt="Définir";

var ptbr_tabLabelNames=new Array("configurar","gerar solução","gerar jogo","gerar dicas","ajuda","sobre");
var en_tabLabelNames=new Array("configure","generate key","generate puzzle","generate hints","help","about");
var it_tabLabelNames=new Array("configurare", "generare chiave", "generare puzzle", "suggerimenti", "help", "about");
var de_tabLabelNames=new Array("Einstellungen", "Schlüssel erzeugen", "Puzzle erzeugen", "Hinweise erzeugen", "Hilfe", "Über");
var sw_tabLabelNames=new Array("namna","fanyazi ufumbuzi","fanyazi zuzua","fanyazi mafumbo","saidia","juu ya");
var es_tabLabelNames=new Array("Configurar", "Generar Clave", "Generar Puzle", "Pistas", "Ayuda", "Acerca De");
var fr_tabLabelNames=new Array("configuration","générer légende","générer puzzle","générer signes","aide","auteur");

var ptbr_minus="menos";
var en_minus="minus";
var it_minus="meno";
var de_minus="minus";
var sw_minus="toa";
var es_minus="menos";
var fr_minus="moins";

var ptbr_times="vezes";
var en_times="times";
var it_times="volte";
var de_times="mal";
var sw_times="kwa";
var es_times="veces";
var fr_times="fois";

var ptbr_plus="mais";
var en_plus="plus";
var it_plus="più";
var de_plus="plus";
var sw_plus="na";
var es_plus="mas";
var fr_plus="et";

var ptbr_upvalue="Atualizar Jogo";
var en_upvalue="Update Puzzle";
var it_upvalue="Aggiornamento Puzzle";
var de_upvalue="Puzzle aktualisieren";
var sw_upvalue="Fanyazi zuzua";
var es_upvalue="Actualizar Juego";
var fr_upvalue="Mettre à jour le Puzzle";

var ptbr_uhvalue="Atualizar Dicas";
var en_uhvalue="Update Hints";
var it_uhvalue="Aggiornamento Consigli";
var de_uhvalue="Hinweise aktualisieren";
var sw_uhvalue="Fanyazi mafumbo";
var es_uhvalue="Actualizar Pistas";
var fr_uhvalue="Mettre à jour les Signes";

var ptbr_acrossTitle="Horizontais";
var en_acrossTitle="Across";
var it_acrossTitle="Orizzontale";
var de_acrossTitle="Horizontal";
var sw_acrossTitle="Horizontal";
var es_acrossTitle="Horizontal";
var fr_acrossTitle="Horizontal";

var ptbr_downTitle="Verticais";
var en_downTitle="Down";
var it_downTitle="Verticale";
var de_downTitle="Vertikal";
var sw_downTitle="Vertical";
var es_downTitle="Vertical";
var fr_downTitle="Vertical";

