import AVFoundation
import Foundation

final class AlarmPlayer {
    private var looping: AVAudioPlayer?
    private var oneshot: AVAudioPlayer?

    func start(name: String) {
        stop()
        activateSession()
        looping = makePlayer(name: name)
        looping?.numberOfLoops = -1
        looping?.play()
    }

    func pulse(name: String) {
        activateSession()
        oneshot = makePlayer(name: name)
        oneshot?.numberOfLoops = 0
        oneshot?.play()
    }

    func stop() {
        looping?.stop()
        oneshot?.stop()
        looping = nil
        oneshot = nil
        try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
    }

    private func activateSession() {
        let session = AVAudioSession.sharedInstance()
        try? session.setCategory(.playback, mode: .default, options: [])
        try? session.setActive(true)
    }

    private func makePlayer(name: String) -> AVAudioPlayer? {
        let id = Sounds.resolve(name).id
        guard let url = Bundle.main.url(forResource: id, withExtension: "wav") else {
            return nil
        }
        let player = try? AVAudioPlayer(contentsOf: url)
        player?.volume = 1
        player?.prepareToPlay()
        return player
    }
}
