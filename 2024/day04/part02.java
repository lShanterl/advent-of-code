import java.io.*;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

public class Main {

    public static void main(String[] args) throws IOException {

        List<String> map = new ArrayList<String>();
        long start = System.nanoTime();

        BufferedReader bf = new BufferedReader( new FileReader("input.txt"));
        String line = bf.readLine();
        while (line != null) {
            map.add(line);
            line = bf.readLine();
        }
        bf.close();

        int occurences = 0;

        for(int i = 0; i < map.size(); i++) {
            for (int j = 0; j < map.get(i).length(); j++) {
                if(map.get(i).charAt(j) == 'A')
                    occurences += searchForWords(map, i, j);
            }
        }
        long end = System.nanoTime();
        System.out.println("Time: " + (float)(end - start) / 1000000f + "ms");

        System.out.println(occurences);
    }
    public static int searchForWords(List<String> map, int i, int j) {
        int occurrences = 0;

        char word1[] = {'_', 'A', '_'};
        char word2[] = {'_', 'A', '_'};

        char sam[] = {'S', 'A', 'M'};
        char mas[] = {'M', 'A', 'S'};

        if(i - 1 >= 0 && j - 1 >= 0 && i + 1 < map.size() && j + 1 < map.get(i).length()) {
            word1[0] = map.get(i - 1).charAt(j - 1);
            word1[2] = map.get(i + 1).charAt(j + 1);

            word2[0] = map.get(i + 1).charAt(j - 1);
            word2[2] = map.get(i - 1).charAt(j + 1);

            if((Arrays.equals(word1,sam) || Arrays.equals(word1,mas)) && (Arrays.equals(word2,sam) || Arrays.equals(word2, mas))) occurrences++;
        }
        return occurrences;
    }
}

