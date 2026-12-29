// rules: Unity.LoadSceneUnknownSceneName Unity.LoadSceneUnexistingScene Unity.LoadSceneWrongIndex Unity.LoadSceneAmbiguousSceneName Unity.LoadSceneDisabledSceneName
namespace UnityEngine { public class Object { } }
namespace UnityEngine.SceneManagement
{
    public enum LoadSceneMode { Single }
    public static class SceneManager
    {
        public static void LoadScene(string sceneName) { }
        public static void LoadScene(int sceneBuildIndex) { }
        public static void LoadScene(string sceneName, LoadSceneMode mode) { }
    }
}
namespace Scenes
{
    using UnityEngine.SceneManagement;

    public class T
    {
        void F()
        {
            SceneManager.LoadScene("Main"); //~ Unity.LoadSceneAmbiguousSceneName
            SceneManager.LoadScene("Off"); //~ Unity.LoadSceneDisabledSceneName
            SceneManager.LoadScene("Nope"); //~ Unity.LoadSceneUnexistingScene
            SceneManager.LoadScene("Scenes/Main");
            SceneManager.LoadScene("Assets/Scenes/Main");
            SceneManager.LoadScene("Assets/Scenes/Main.unity");
            SceneManager.LoadScene("Assets/Scenes/Off.unity"); //~ Unity.LoadSceneDisabledSceneName
            SceneManager.LoadScene(0);
            SceneManager.LoadScene(2);
            SceneManager.LoadScene(3); //~ Unity.LoadSceneWrongIndex
            SceneManager.LoadScene(sceneName: "Main"); //~ Unity.LoadSceneAmbiguousSceneName
        }
    }
}
