import java.io.*;
import java.util.ArrayList;
import java.util.List;


//TIP To <b>Run</b> code, press <shortcut actionId="Run"/> or
// click the <icon src="AllIcons.Actions.Execute"/> icon in the gutter.
public class Main {
    final static String word = "XMAS";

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
                if(map.get(i).charAt(j) == 'X')
                    occurences += searchForWords(map, i, j);
            }
        }
        long end = System.nanoTime();
        System.out.println("Time: " + (float)(end - start) / 1000000f + "ms");

        System.out.println(occurences);
    }
    public static int searchForWords(List<String> map, int i, int j) {
        int occurrences = 0;

        int directions[][] = {
                {-1,  0},   // Up
                {1,   0},   // Down
                {0,  -1},   // Left
                {0,   1},   // Right
                {-1, -1},   // Up-Left
                {-1,  1},   // Up-Right
                {1,  -1},   // Down-Left
                {1,   1}    // Down-Right
        };


        for(int dir[]: directions){
            String str = "X";

            for(int k = 1; k < word.length(); k++){
                int eggI = i + k * dir[0];
                int eggJ = j + k * dir[1];

                if(eggI < 0 || eggI >= map.size() || eggJ < 0 || eggJ >= map.get(eggI).length() || str.charAt(str.length() - 1) != word.charAt(k - 1))
                    break;
                else{
                    str += map.get(eggI).charAt(eggJ);
                }
            }

            if(str.equals(word))
                occurrences++;
        }
        return occurrences;
    }
}
